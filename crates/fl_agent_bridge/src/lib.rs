mod transport;
mod websocket;
pub use transport::{MemTransport, Transport, TransportError, mem_pair};
pub use websocket::WebSocketTransport;

use serde::Deserialize;

use serde_json::{Value, json};
use std::time::Duration;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BridgeState {
    Stopped,
    Starting,
    Ready,
    Busy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmPolicy {
    Deny,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OutboundEvent {
    pub kind: String,
    pub data: Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskState {
    Queued,
    Active,
    Done,
    Stopped,
}
#[derive(Debug, Clone, PartialEq)]
pub enum FreefallEvent {
    SessionCreated {
        session_id: String,
    },
    Commands {
        task_id: String,
        commands: Vec<String>,
    },
    ConfirmRequest {
        confirm_id: String,
        command_id: String,
    },
    TaskUpdated {
        task_id: String,
        state: TaskState,
        title: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum AgentEvent {
    SessionReady {
        session_id: String,
    },
    PlanReady {
        task_id: String,
        commands: Vec<String>,
    },
    ConfirmationDenied {
        confirm_id: String,
    },
    TaskUpdated {
        task_id: String,
        state: TaskState,
        title: String,
    },
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum BridgeError {
    #[error("bridge is already running")]
    AlreadyRunning,
    #[error("bridge is not ready")]
    NotReady,
    #[error("bridge receive timed out")]
    Timeout,
    #[error("bridge received an invalid protocol event")]
    Protocol,
    #[error("bridge peer disconnected")]
    Disconnected,
    #[error("bridge is stopped")]
    Stopped,
}

#[derive(Debug, Error)]
pub enum ProtocolError {
    #[error("invalid envelope: {0}")]
    InvalidEnvelope(#[from] serde_json::Error),
    #[error("unsupported event direction for {0}")]
    WrongDirection(String),
    #[error("unsupported event type: {0}")]
    UnknownEvent(String),
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    #[serde(rename = "type")]
    kind: String,
    #[allow(dead_code)]
    id: Option<String>,
    #[allow(dead_code)]
    session: Option<String>,
    #[allow(dead_code)]
    ts: f64,
    data: Value,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SessionCreatedPayload {
    session_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CommandsPayload {
    task_id: String,
    commands: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TaskUpdatedPayload {
    task_id: String,
    state: TaskStateWire,
    title: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
enum TaskStateWire {
    Queued,
    Active,
    Done,
    Stopped,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConfirmRequestPayload {
    confirm_id: String,
    cmd_id: String,
}

impl From<TaskStateWire> for TaskState {
    fn from(state: TaskStateWire) -> Self {
        match state {
            TaskStateWire::Queued => Self::Queued,
            TaskStateWire::Active => Self::Active,
            TaskStateWire::Done => Self::Done,
            TaskStateWire::Stopped => Self::Stopped,
        }
    }
}

pub fn decode_event(value: &Value) -> Result<FreefallEvent, ProtocolError> {
    let envelope: Envelope = serde_json::from_value(value.clone())?;
    match envelope.kind.as_str() {
        "session.created" => Ok(FreefallEvent::SessionCreated {
            session_id: serde_json::from_value::<SessionCreatedPayload>(envelope.data)?.session_id,
        }),
        "computer.commands" => {
            let payload: CommandsPayload = serde_json::from_value(envelope.data)?;
            Ok(FreefallEvent::Commands {
                task_id: payload.task_id,
                commands: payload.commands,
            })
        }
        "confirm.request" => {
            let payload: ConfirmRequestPayload = serde_json::from_value(envelope.data)?;
            Ok(FreefallEvent::ConfirmRequest {
                confirm_id: payload.confirm_id,
                command_id: payload.cmd_id,
            })
        }
        "task.updated" => {
            let payload: TaskUpdatedPayload = serde_json::from_value(envelope.data)?;
            Ok(FreefallEvent::TaskUpdated {
                task_id: payload.task_id,
                state: payload.state.into(),
                title: payload.title,
            })
        }
        "input.text.append" | "computer.command.results" | "confirm.reply" => {
            Err(ProtocolError::WrongDirection(envelope.kind))
        }
        other => Err(ProtocolError::UnknownEvent(other.into())),
    }
}

pub struct AgentBridge {
    state: BridgeState,
    session_id: Option<String>,
    outbound: Option<OutboundEvent>,
    cancelled_task: Option<String>,
    executed_commands: usize,
    transport: Option<Box<dyn Transport + Send>>,
}

impl Default for AgentBridge {
    fn default() -> Self {
        Self {
            state: BridgeState::Stopped,
            session_id: None,
            outbound: None,
            cancelled_task: None,
            executed_commands: 0,
            transport: None,
        }
    }
}

impl AgentBridge {
    pub fn with_transport(transport: impl Transport + Send + 'static) -> Self {
        Self {
            transport: Some(Box::new(transport)),
            ..Self::default()
        }
    }

    pub fn into_transport(mut self) -> Result<Box<dyn Transport + Send>, BridgeError> {
        self.transport.take().ok_or(BridgeError::NotReady)
    }

    pub fn state(&self) -> BridgeState {
        self.state
    }

    pub fn mode(&self) -> &'static str {
        "dry-run"
    }

    pub fn confirm_policy(&self) -> ConfirmPolicy {
        ConfirmPolicy::Deny
    }

    pub fn start(&mut self) -> Result<OutboundEvent, BridgeError> {
        if self.state != BridgeState::Stopped {
            return Err(BridgeError::AlreadyRunning);
        }
        self.state = BridgeState::Starting;
        let event = OutboundEvent {
            kind: "session.create".into(),
            data: json!({"mode": "dry-run"}),
        };
        self.outbound = Some(event.clone());
        if let Some(transport) = self.transport.as_mut() {
            transport
                .send_text(
                    serde_json::to_string(&json!({
                        "type": event.kind,
                        "id": "freelink-session-create",
                        "session": null,
                        "ts": 0,
                        "data": event.data
                    }))
                    .map_err(|_| BridgeError::NotReady)?,
                )
                .map_err(|_| BridgeError::NotReady)?;
            self.outbound = None;
        }
        Ok(event)
    }

    pub fn handle(&mut self, event: FreefallEvent) -> Result<Option<AgentEvent>, BridgeError> {
        match event {
            FreefallEvent::SessionCreated { session_id } => {
                if self.state != BridgeState::Starting {
                    return Err(BridgeError::NotReady);
                }
                self.session_id = Some(session_id.clone());
                self.state = BridgeState::Ready;
                Ok(Some(AgentEvent::SessionReady { session_id }))
            }
            FreefallEvent::Commands { task_id, commands } => {
                if self.state == BridgeState::Stopped {
                    return Ok(None);
                }
                if self.cancelled_task.as_deref() == Some(task_id.as_str()) {
                    return Ok(None);
                }
                if self.state != BridgeState::Ready && self.state != BridgeState::Busy {
                    return Err(BridgeError::NotReady);
                }
                self.state = BridgeState::Busy;
                self.outbound = Some(OutboundEvent {
                    kind: "computer.command.results".into(),
                    data: json!({"task_id": task_id, "results": commands.iter().map(|command| json!({"line": command, "ok": true, "observed": {"via": "dry-run"}})).collect::<Vec<_>>() }),
                });
                self.state = BridgeState::Ready;
                Ok(Some(AgentEvent::PlanReady { task_id, commands }))
            }
            FreefallEvent::ConfirmRequest {
                confirm_id,
                command_id: _,
            } => {
                if self.state == BridgeState::Stopped {
                    return Ok(None);
                }
                self.outbound = Some(OutboundEvent {
                    kind: "confirm.reply".into(),
                    data: json!({"confirm_id": confirm_id, "approved": false}),
                });
                Ok(Some(AgentEvent::ConfirmationDenied { confirm_id }))
            }
            FreefallEvent::TaskUpdated {
                task_id,
                state,
                title,
            } => Ok(Some(AgentEvent::TaskUpdated {
                task_id,
                state,
                title,
            })),
        }
    }

    pub fn poll(&mut self, deadline: Duration) -> Result<Option<AgentEvent>, BridgeError> {
        let text = {
            let Some(transport) = self.transport.as_mut() else {
                return Err(BridgeError::NotReady);
            };
            match transport.recv(deadline) {
                Err(TransportError::Timeout) => return Err(BridgeError::Timeout),
                Err(TransportError::Closed) => {
                    self.state = BridgeState::Stopped;
                    return Err(BridgeError::Disconnected);
                }
                Err(TransportError::NonLoopback) => return Err(BridgeError::Disconnected),
                Ok(Some(text)) => text,
                Ok(None) => {
                    self.state = BridgeState::Stopped;
                    return Err(BridgeError::Disconnected);
                }
            }
        };
        let value: Value = serde_json::from_str(&text).map_err(|_| BridgeError::Protocol)?;
        let event = decode_event(&value).map_err(|_| BridgeError::Protocol)?;
        let result = self.handle(event)?;
        if let Some(outbound) = self.take_outbound() {
            let text = serde_json::to_string(&json!({
                "type": outbound.kind,
                "id": "freelink-event",
                "session": self.session_id,
                "ts": 0,
                "data": outbound.data
            }))
            .map_err(|_| BridgeError::NotReady)?;
            self.transport
                .as_mut()
                .ok_or(BridgeError::NotReady)?
                .send_text(text)
                .map_err(|_| BridgeError::NotReady)?;
        }
        Ok(result)
    }

    pub fn stop(&mut self, _reason: &str) -> Result<(), BridgeError> {
        if self.state == BridgeState::Stopped {
            return Ok(());
        }
        if let Some(transport) = self.transport.as_mut() {
            transport.close();
        }
        self.state = BridgeState::Stopped;
        self.outbound = Some(OutboundEvent {
            kind: "computer.input.nack".into(),
            data: json!({"scope": "escape"}),
        });
        Ok(())
    }

    pub fn cancel(&mut self, task_id: &str) -> Result<(), BridgeError> {
        if self.state == BridgeState::Stopped {
            return Err(BridgeError::Stopped);
        }
        self.cancelled_task = Some(task_id.into());
        Ok(())
    }

    pub fn take_outbound(&mut self) -> Option<OutboundEvent> {
        self.outbound.take()
    }

    pub fn executed_commands(&self) -> usize {
        self.executed_commands
    }
}
