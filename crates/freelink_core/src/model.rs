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

    pub fn from_path(session_id: String, path: &DataPath) -> Self {
        Self {
            id: format!(
                "audit-data-path-{}-{}",
                path.kind.as_str(),
                path.destination
            ),
            session_id,
            kind: format!("data_path.{}", path.state.as_str()),
            provider: Some(path.destination.clone()),
            redacted: true,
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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum DataPathKind {
    #[serde(rename = "local_transcription")]
    LocalTranscription,
    #[serde(rename = "cloud_provider")]
    CloudProvider,
    #[serde(rename = "screen_capture")]
    ScreenCapture,
    #[serde(rename = "live_streaming")]
    LiveStreaming,
}

impl DataPathKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::LocalTranscription => "local_transcription",
            Self::CloudProvider => "cloud_provider",
            Self::ScreenCapture => "screen_capture",
            Self::LiveStreaming => "live_streaming",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum DataTransferState {
    #[serde(rename = "planned")]
    Planned,
    #[serde(rename = "sent")]
    Sent,
    #[serde(rename = "failed")]
    Failed,
}

impl DataTransferState {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Planned => "planned",
            Self::Sent => "sent",
            Self::Failed => "failed",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DataPath {
    pub kind: DataPathKind,
    pub destination: String,
    pub fields: Vec<String>,
    pub state: DataTransferState,
}

impl DataPath {
    pub fn planned(kind: DataPathKind, destination: String, fields: Vec<String>) -> Self {
        Self {
            kind,
            destination,
            fields,
            state: DataTransferState::Planned,
        }
    }

    pub fn sent(kind: DataPathKind, destination: String, fields: Vec<String>) -> Self {
        Self {
            kind,
            destination,
            fields,
            state: DataTransferState::Sent,
        }
    }

    pub fn failed(kind: DataPathKind, destination: String, fields: Vec<String>) -> Self {
        Self {
            kind,
            destination,
            fields,
            state: DataTransferState::Failed,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DataPathObservation {
    pub task_id: String,
    pub started_at: u64,
    pub stopped_at: Option<u64>,
    pub paths: Vec<DataPath>,
}

impl DataPathObservation {
    pub fn new(task_id: String, started_at: u64) -> Self {
        Self {
            task_id,
            started_at,
            stopped_at: None,
            paths: Vec::new(),
        }
    }

    pub fn record(&mut self, path: DataPath) -> Result<(), &'static str> {
        if self.stopped_at.is_some() {
            return Err("observation already stopped");
        }
        self.paths.push(path);
        Ok(())
    }

    pub fn stop(&mut self, stopped_at: u64) -> Result<(), &'static str> {
        if stopped_at < self.started_at {
            return Err("stop precedes start");
        }
        if self.stopped_at.is_none() {
            self.stopped_at = Some(stopped_at);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionLifecycle {
    start_clock: u64,
    started: Option<u64>,
    stopped: Option<u64>,
}

impl SessionLifecycle {
    pub fn new(started_at: u64) -> Self {
        Self {
            start_clock: started_at,
            started: None,
            stopped: None,
        }
    }

    pub fn start(&mut self) -> Result<(), &'static str> {
        if self.started.is_some() {
            return Err("already started");
        }
        self.started = Some(self.start_clock);
        Ok(())
    }

    pub fn stop(&mut self, stopped_at: u64) -> Result<(), &'static str> {
        if self.stopped.is_none() {
            self.stopped = Some(stopped_at);
        }
        Ok(())
    }

    pub fn started_at(&self) -> Option<u64> {
        self.started
    }

    pub fn stopped_at(&self) -> Option<u64> {
        self.stopped
    }
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default)]
pub struct LocalDataPolicy {
    pub retain_raw_audio: bool,
    pub retain_fullscreen_screenshots: bool,
}
