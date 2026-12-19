use std::path::Path;

use serde_json::Value;
use sqlite::Connection;
use thiserror::Error;

use crate::store::{CURRENT_SCHEMA_VERSION, Store, StoreError};

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PersistenceError {
    #[error("database error")]
    Database,
    #[error("unsupported schema version")]
    UnsupportedSchema,
    #[error("invalid snapshot")]
    InvalidSnapshot,
}

pub struct SqliteStore {
    connection: Connection,
}

impl SqliteStore {
    pub fn open(path: &Path) -> Result<Self, PersistenceError> {
        let connection = Connection::open(path).map_err(|_| PersistenceError::Database)?;
        connection
            .execute(
                "CREATE TABLE IF NOT EXISTS freelink_snapshot (
                    id INTEGER PRIMARY KEY CHECK (id = 1),
                    schema_version INTEGER NOT NULL,
                    snapshot_json TEXT NOT NULL
                )",
            )
            .map_err(|_| PersistenceError::Database)?;
        Ok(Self { connection })
    }

    pub fn save_store(&self, store: &Store) -> Result<(), PersistenceError> {
        let snapshot = store.snapshot_json().map_err(map_store_error)?;
        self.save_snapshot(&snapshot)
    }

    pub fn save_snapshot(&self, snapshot: &Value) -> Result<(), PersistenceError> {
        let version = snapshot
            .get("schema_version")
            .and_then(Value::as_u64)
            .ok_or(PersistenceError::InvalidSnapshot)?;
        validate_version(version)?;
        let json =
            serde_json::to_string(snapshot).map_err(|_| PersistenceError::InvalidSnapshot)?;
        self.connection
            .execute("BEGIN IMMEDIATE")
            .map_err(|_| PersistenceError::Database)?;
        let mut statement = self
            .connection
            .prepare(
                "INSERT INTO freelink_snapshot (id, schema_version, snapshot_json)
                 VALUES (1, ?, ?)
                 ON CONFLICT(id) DO UPDATE SET schema_version = excluded.schema_version,
                 snapshot_json = excluded.snapshot_json",
            )
            .map_err(|_| PersistenceError::Database)?;
        let result = statement
            .bind((1usize, version as i64))
            .and_then(|_| statement.bind((2usize, json.as_str())))
            .and_then(|_| statement.next())
            .map_err(|_| PersistenceError::Database);
        match result {
            Ok(sqlite::State::Done) => self
                .connection
                .execute("COMMIT")
                .map_err(|_| PersistenceError::Database),
            Ok(sqlite::State::Row) => Err(PersistenceError::Database),
            Err(_) => {
                let _ = self.connection.execute("ROLLBACK");
                Err(PersistenceError::Database)
            }
        }
    }

    pub fn load_snapshot(&self) -> Result<Value, PersistenceError> {
        let statement = self
            .connection
            .prepare("SELECT schema_version, snapshot_json FROM freelink_snapshot WHERE id = 1")
            .map_err(|_| PersistenceError::Database)?;
        let row = statement
            .into_iter()
            .next()
            .ok_or(PersistenceError::InvalidSnapshot)?
            .map_err(|_| PersistenceError::Database)?;
        let version = row
            .read::<i64, _>(0)
            .try_into()
            .map_err(|_| PersistenceError::InvalidSnapshot)?;
        validate_version(version)?;
        let json = row.read::<&str, _>(1).to_owned();
        serde_json::from_str(&json).map_err(|_| PersistenceError::InvalidSnapshot)
    }

    pub fn cleanup_task(&self, task_id: &str) -> Result<bool, PersistenceError> {
        let snapshot = self.load_snapshot()?;
        let mut changed = false;
        let mut snapshot = snapshot;
        for key in ["tasks", "path_observations"] {
            if let Some(items) = snapshot.get_mut(key).and_then(Value::as_array_mut) {
                let before = items.len();
                items.retain(|item| {
                    let field = if key == "tasks" { "id" } else { "task_id" };
                    item.get(field).and_then(Value::as_str) != Some(task_id)
                });
                changed |= before != items.len();
            }
        }
        if changed {
            self.save_snapshot(&snapshot)?;
        }
        Ok(changed)
    }
}

fn validate_version(version: u64) -> Result<(), PersistenceError> {
    if version > CURRENT_SCHEMA_VERSION {
        Err(PersistenceError::UnsupportedSchema)
    } else {
        Ok(())
    }
}

fn map_store_error(error: StoreError) -> PersistenceError {
    match error {
        StoreError::UnsupportedSchema => PersistenceError::UnsupportedSchema,
        StoreError::InvalidSnapshot => PersistenceError::InvalidSnapshot,
    }
}
