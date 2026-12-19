use std::collections::HashMap;

use serde::Deserialize;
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

#[derive(Deserialize)]
struct SnapshotEntities {
    devices: Vec<Device>,
    sessions: Vec<SessionRecord>,
    tasks: Vec<TaskRecord>,
    audit_events: Vec<AuditEvent>,
    path_observations: Vec<DataPathObservation>,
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

    pub fn open_session(&mut self, session: SessionRecord) -> Result<SessionRecord, StoreError> {
        if !self.devices.contains_key(&session.device_id) {
            return Err(StoreError::InvalidSnapshot);
        }
        self.sessions.insert(session.id.clone(), session.clone());
        Ok(session)
    }

    pub fn add_task(&mut self, task: TaskRecord) -> Result<TaskRecord, StoreError> {
        if !self.sessions.contains_key(&task.session_id) {
            return Err(StoreError::InvalidSnapshot);
        }
        self.tasks.insert(task.id.clone(), task.clone());
        Ok(task)
    }

    pub fn record_audit(&mut self, event: AuditEvent) -> Result<(), StoreError> {
        if !self.sessions.contains_key(&event.session_id) {
            return Err(StoreError::InvalidSnapshot);
        }
        self.audits.push(event);
        Ok(())
    }

    pub fn record_path_observation(
        &mut self,
        observation: DataPathObservation,
    ) -> Result<(), StoreError> {
        if observation.stopped_at.is_none() || !self.tasks.contains_key(&observation.task_id) {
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

    pub fn migrate_snapshot(mut snapshot: Value) -> Result<Value, StoreError> {
        let version = snapshot
            .get("schema_version")
            .and_then(Value::as_u64)
            .ok_or(StoreError::InvalidSnapshot)?;
        if version > CURRENT_SCHEMA_VERSION {
            return Err(StoreError::UnsupportedSchema);
        }
        if version == 0 {
            let object = snapshot
                .as_object_mut()
                .ok_or(StoreError::InvalidSnapshot)?;
            object.insert("schema_version".into(), json!(CURRENT_SCHEMA_VERSION));
            object
                .entry("path_observations")
                .or_insert_with(|| json!([]));
        }
        Ok(snapshot)
    }

    pub fn load_snapshot(&mut self, snapshot: Value) -> Result<(), StoreError> {
        let snapshot = Self::migrate_snapshot(snapshot)?;
        let entities: SnapshotEntities =
            serde_json::from_value(snapshot).map_err(|_| StoreError::InvalidSnapshot)?;
        let mut restored = Self::new();
        for device in entities.devices {
            if restored.devices.insert(device.id.clone(), device).is_some() {
                return Err(StoreError::InvalidSnapshot);
            }
        }
        for session in entities.sessions {
            if restored
                .sessions
                .insert(session.id.clone(), session)
                .is_some()
            {
                return Err(StoreError::InvalidSnapshot);
            }
        }
        for task in entities.tasks {
            if restored.tasks.insert(task.id.clone(), task).is_some() {
                return Err(StoreError::InvalidSnapshot);
            }
        }
        restored.audits = entities.audit_events;
        for observation in entities.path_observations {
            restored.record_path_observation(observation)?;
        }
        if restored
            .sessions
            .values()
            .any(|session| !restored.devices.contains_key(&session.device_id))
            || restored
                .tasks
                .values()
                .any(|task| !restored.sessions.contains_key(&task.session_id))
            || restored
                .audits
                .iter()
                .any(|audit| !restored.sessions.contains_key(&audit.session_id))
            || restored
                .path_observations
                .iter()
                .any(|observation| !restored.tasks.contains_key(&observation.task_id))
        {
            return Err(StoreError::InvalidSnapshot);
        }
        *self = restored;
        Ok(())
    }
}
