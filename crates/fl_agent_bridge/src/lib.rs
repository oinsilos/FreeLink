use serde_json::{Value, json};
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
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum BridgeError {
    #[error("bridge is already running")]
    AlreadyRunning,
    #[error("bridge is not ready")]
    NotReady,
    #[error("bridge is stopped")]
    Stopped,
}

pub struct AgentBridge {
    state: BridgeState,
    session_id: Option<String>,
    outbound: Option<OutboundEvent>,
    cancelled_task: Option<String>,
    executed_commands: usize,
}

impl Default for AgentBridge {
    fn default() -> Self {
        Self {
            state: BridgeState::Stopped,
            session_id: None,
            outbound: None,
            cancelled_task: None,
            executed_commands: 0,
        }
    }
}

impl AgentBridge {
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
        }
    }

    pub fn stop(&mut self, _reason: &str) -> Result<(), BridgeError> {
        if self.state == BridgeState::Stopped {
            return Ok(());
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
