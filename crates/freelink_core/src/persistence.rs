use std::path::Path;

use serde_json::Value;
use sqlite::Connection;
use thiserror::Error;

use crate::artifact_cleanup::{ArtifactCleanupError, cleanup_task_artifacts};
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

const FORBIDDEN_SNAPSHOT_FIELDS: [&str; 4] =
    ["token", "screen_text", "raw_audio", "fullscreen_screenshot"];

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
        let snapshot = Store::migrate_snapshot(snapshot.clone()).map_err(map_store_error)?;
        validate_snapshot_privacy(&snapshot)?;
        snapshot_version(&snapshot)?;
        self.transaction(|| {
            self.read_snapshot()?;
            self.write_snapshot(&snapshot)
        })
    }

    fn write_snapshot(&self, snapshot: &Value) -> Result<(), PersistenceError> {
        let version = snapshot_version(snapshot)?;
        let json =
            serde_json::to_string(snapshot).map_err(|_| PersistenceError::InvalidSnapshot)?;
        let mut statement = self
            .connection
            .prepare(
                "INSERT INTO freelink_snapshot (id, schema_version, snapshot_json)
                 VALUES (1, ?, ?)
                 ON CONFLICT(id) DO UPDATE SET schema_version = excluded.schema_version,
                 snapshot_json = excluded.snapshot_json",
            )
            .map_err(|_| PersistenceError::Database)?;
        let state = statement
            .bind((1usize, version as i64))
            .and_then(|_| statement.bind((2usize, json.as_str())))
            .and_then(|_| statement.next())
            .map_err(|_| PersistenceError::Database)?;
        if state != sqlite::State::Done {
            return Err(PersistenceError::Database);
        }
        Ok(())
    }

    fn transaction<T>(
        &self,
        operation: impl FnOnce() -> Result<T, PersistenceError>,
    ) -> Result<T, PersistenceError> {
        self.connection
            .execute("BEGIN IMMEDIATE")
            .map_err(|_| PersistenceError::Database)?;
        let result = operation().and_then(|value| {
            self.connection
                .execute("COMMIT")
                .map_err(|_| PersistenceError::Database)?;
            Ok(value)
        });
        if result.is_err() {
            let _ = self.connection.execute("ROLLBACK");
        }
        result
    }

    pub fn load_snapshot(&self) -> Result<Value, PersistenceError> {
        self.read_snapshot()?
            .ok_or(PersistenceError::InvalidSnapshot)
    }

    fn read_snapshot(&self) -> Result<Option<Value>, PersistenceError> {
        let statement = self
            .connection
            .prepare("SELECT schema_version, snapshot_json FROM freelink_snapshot WHERE id = 1")
            .map_err(|_| PersistenceError::Database)?;
        let Some(row) = statement.into_iter().next() else {
            return Ok(None);
        };
        let row = row.map_err(|_| PersistenceError::Database)?;
        let version: u64 = row
            .try_read::<i64, _>(0)
            .map_err(|_| PersistenceError::InvalidSnapshot)?
            .try_into()
            .map_err(|_| PersistenceError::InvalidSnapshot)?;
        validate_version(version)?;
        let json = row
            .try_read::<&str, _>(1)
            .map_err(|_| PersistenceError::InvalidSnapshot)?;
        let snapshot: Value =
            serde_json::from_str(json).map_err(|_| PersistenceError::InvalidSnapshot)?;
        validate_snapshot_privacy(&snapshot)?;
        if snapshot.get("schema_version").and_then(Value::as_u64) != Some(version) {
            return Err(PersistenceError::InvalidSnapshot);
        }
        Ok(Some(snapshot))
    }

    pub fn cleanup_task_with_artifacts(
        &self,
        task_id: &str,
        artifact_root: &Path,
    ) -> Result<bool, PersistenceError> {
        let changed = self.cleanup_task(task_id)?;
        let artifacts_removed =
            cleanup_task_artifacts(artifact_root, task_id).map_err(map_artifact_error)?;
        Ok(changed || artifacts_removed)
    }

    pub fn cleanup_task(&self, task_id: &str) -> Result<bool, PersistenceError> {
        self.transaction(|| {
            let mut snapshot = self.load_snapshot()?;
            let mut changed = false;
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
                self.write_snapshot(&snapshot)?;
            }
            Ok(changed)
        })
    }
}

fn validate_snapshot_privacy(snapshot: &Value) -> Result<(), PersistenceError> {
    match snapshot {
        Value::Object(fields) => {
            if fields
                .keys()
                .any(|key| FORBIDDEN_SNAPSHOT_FIELDS.contains(&key.as_str()))
            {
                return Err(PersistenceError::InvalidSnapshot);
            }
            for value in fields.values() {
                validate_snapshot_privacy(value)?;
            }
        }
        Value::Array(values) => {
            for value in values {
                validate_snapshot_privacy(value)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn snapshot_version(snapshot: &Value) -> Result<u64, PersistenceError> {
    let version = snapshot
        .get("schema_version")
        .and_then(Value::as_u64)
        .ok_or(PersistenceError::InvalidSnapshot)?;
    validate_version(version)?;
    Ok(version)
}

fn validate_version(version: u64) -> Result<(), PersistenceError> {
    if version > CURRENT_SCHEMA_VERSION {
        Err(PersistenceError::UnsupportedSchema)
    } else {
        Ok(())
    }
}

fn map_artifact_error(error: ArtifactCleanupError) -> PersistenceError {
    match error {
        ArtifactCleanupError::InvalidTaskId => PersistenceError::InvalidSnapshot,
        ArtifactCleanupError::Io => PersistenceError::Database,
    }
}

fn map_store_error(error: StoreError) -> PersistenceError {
    match error {
        StoreError::UnsupportedSchema => PersistenceError::UnsupportedSchema,
        StoreError::InvalidSnapshot => PersistenceError::InvalidSnapshot,
    }
}
