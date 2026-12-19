use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub platform: String,
}

impl Device {
    pub fn new(name: String, platform: String) -> Self {
        Self {
            id: format!("device-{}", name.to_lowercase().replace(' ', "-")),
            name,
            platform,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionRecord {
    pub id: String,
    pub device_id: String,
}

impl SessionRecord {
    pub fn new(device_id: String) -> Self {
        Self {
            id: format!("session-{}", device_id),
            device_id,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskRecord {
    pub id: String,
    pub session_id: String,
    pub title: String,
}

impl TaskRecord {
    pub fn new(session_id: String, title: String) -> Self {
        Self {
            id: format!("task-{}", title),
            session_id,
            title,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEvent {
    pub id: String,
    pub session_id: String,
    pub kind: String,
    pub provider: Option<String>,
    pub redacted: bool,
}

impl AuditEvent {
    pub fn task_created(session_id: String, title: String) -> Self {
        Self {
            id: format!("audit-{}", title),
            session_id,
            kind: "task.created".into(),
            provider: None,
            redacted: false,
        }
    }

    pub fn provider_call(
        session_id: String,
        provider: String,
        _token: String,
        _screen_text: String,
    ) -> Self {
        Self {
            id: "audit-provider-call".into(),
            session_id,
            kind: "provider.call".into(),
            provider: Some(provider),
            redacted: true,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default)]
pub struct LocalDataPolicy {
    pub retain_raw_audio: bool,
    pub retain_fullscreen_screenshots: bool,
}
