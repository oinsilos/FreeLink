use std::collections::HashMap;

use serde_json::{Value, json};
use thiserror::Error;

use crate::model::{AuditEvent, DataPathObservation, Device, SessionRecord, TaskRecord};

pub const CURRENT_SCHEMA_VERSION: u64 = 1;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum StoreError {
    #[error("unsupported schema version")]
    UnsupportedSchema,
    #[error("invalid snapshot")]
    InvalidSnapshot,
}

#[derive(Default)]
pub struct Store {
    devices: HashMap<String, Device>,
    sessions: HashMap<String, SessionRecord>,
    tasks: HashMap<String, TaskRecord>,
    audits: Vec<AuditEvent>,
    path_observations: Vec<DataPathObservation>,
}

impl Store {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_device(&mut self, device: Device) -> Device {
        self.devices.insert(device.id.clone(), device.clone());
        device
    }

    pub fn open_session(&mut self, session: SessionRecord) -> SessionRecord {
        self.sessions.insert(session.id.clone(), session.clone());
        session
    }

    pub fn add_task(&mut self, task: TaskRecord) -> TaskRecord {
        self.tasks.insert(task.id.clone(), task.clone());
        task
    }

    pub fn record_audit(&mut self, event: AuditEvent) {
        self.audits.push(event);
    }

    pub fn record_path_observation(
        &mut self,
        observation: DataPathObservation,
    ) -> Result<(), StoreError> {
        if observation.stopped_at.is_none() {
            return Err(StoreError::InvalidSnapshot);
        }
        self.path_observations.push(observation);
        Ok(())
    }

    pub fn snapshot_json(&self) -> Result<Value, StoreError> {
        Ok(json!({
            "schema_version": CURRENT_SCHEMA_VERSION,
            "devices": self.devices.values().collect::<Vec<_>>(),
            "sessions": self.sessions.values().collect::<Vec<_>>(),
            "tasks": self.tasks.values().collect::<Vec<_>>(),
            "audit_events": self.audits,
            "path_observations": self.path_observations,
        }))
    }

    pub fn load_snapshot(&self, snapshot: Value) -> Result<(), StoreError> {
        let version = snapshot
            .get("schema_version")
            .and_then(Value::as_u64)
            .ok_or(StoreError::InvalidSnapshot)?;
        if version > CURRENT_SCHEMA_VERSION {
            return Err(StoreError::UnsupportedSchema);
        }
        Ok(())
    }
}
