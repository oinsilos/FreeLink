use std::{
    collections::{HashMap, HashSet, VecDeque},
    sync::{Arc, Mutex},
};

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub fn init_app() {}

pub fn core_version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}

pub fn create_session_snapshot(peer_id: String) -> String {
    let mut manager = SessionManager::new();
    let session = manager.create_session(peer_id);
    serde_json::to_string(&session.snapshot()).expect("session snapshot is serializable")
}

pub fn cancel_task_preview() -> bool {
    let mut manager = SessionManager::new();
    let session = manager.create_session("preview".into());
    let task = session
        .start_task("preview".into())
        .expect("preview task should start");
    manager
        .cancel_task(session.id(), task)
        .expect("preview task should cancel")
}

pub type TaskId = u64;

#[flutter_rust_bridge::frb(ignore)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TaskState {
    Ready,
    Active,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[flutter_rust_bridge::frb(ignore)]
pub enum SessionEvent {
    Ready,
    TaskCancelled { task_id: TaskId },
}

#[flutter_rust_bridge::frb(ignore)]
#[derive(Debug, Clone, Serialize)]
pub struct SessionSnapshot {
    pub id: String,
    pub peer_id: String,
    pub state: TaskState,
    pub tasks: Vec<TaskSnapshot>,
}

#[flutter_rust_bridge::frb(ignore)]
#[derive(Debug, Clone, Serialize)]
pub struct TaskSnapshot {
    pub id: TaskId,
    pub title: String,
    pub state: TaskState,
}

#[flutter_rust_bridge::frb(ignore)]
#[derive(Debug, Clone)]
pub struct Session {
    id: String,
    peer_id: String,
    tasks: Arc<Mutex<Vec<TaskSnapshot>>>,
}

impl Session {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn peer_id(&self) -> &str {
        &self.peer_id
    }

    pub fn state(&self) -> TaskState {
        TaskState::Ready
    }

    pub fn start_task(&self, title: String) -> Result<TaskId, CoreError> {
        let mut tasks = self.tasks.lock().unwrap();
        let task_id = tasks.last().map_or(1, |task| task.id + 1);
        tasks.push(TaskSnapshot {
            id: task_id,
            title,
            state: TaskState::Active,
        });
        Ok(task_id)
    }

    pub fn snapshot(&self) -> SessionSnapshot {
        SessionSnapshot {
            id: self.id.clone(),
            peer_id: self.peer_id.clone(),
            state: self.state(),
            tasks: self.tasks.lock().unwrap().clone(),
        }
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum CoreError {
    #[error("session not found")]
    SessionNotFound,
    #[error("task not found")]
    TaskNotFound,
}

#[flutter_rust_bridge::frb(ignore)]
#[derive(Debug, Clone)]
pub struct EventSubscription {
    queue: Arc<Mutex<VecDeque<SessionEvent>>>,
}

impl EventSubscription {
    pub fn try_next(&self) -> Option<SessionEvent> {
        self.queue.lock().unwrap().pop_front()
    }
}

#[flutter_rust_bridge::frb(ignore)]
pub struct SessionManager {
    sessions: HashMap<String, Session>,
    subscriptions: HashMap<String, Vec<Arc<Mutex<VecDeque<SessionEvent>>>>>,
    cancelled: HashSet<(String, TaskId)>,
    next_session_id: u64,
}

impl Default for SessionManager {
    fn default() -> Self {
        Self::new()
    }
}

impl SessionManager {
    pub fn new() -> Self {
        Self {
            sessions: HashMap::new(),
            subscriptions: HashMap::new(),
            cancelled: HashSet::new(),
            next_session_id: 1,
        }
    }

    pub fn create_session(&mut self, peer_id: String) -> Session {
        let id = format!("session-{}", self.next_session_id);
        self.next_session_id += 1;
        let session = Session {
            id: id.clone(),
            peer_id,
            tasks: Arc::new(Mutex::new(Vec::new())),
        };
        self.sessions.insert(id, session.clone());
        session
    }

    pub fn subscribe(&mut self, session_id: &str) -> Option<EventSubscription> {
        if !self.sessions.contains_key(session_id) {
            return None;
        }
        let queue = Arc::new(Mutex::new(VecDeque::new()));
        self.subscriptions
            .entry(session_id.to_owned())
            .or_default()
            .push(queue.clone());
        Some(EventSubscription { queue })
    }

    pub fn publish(&self, session_id: &str, event: SessionEvent) -> Result<(), CoreError> {
        if !self.sessions.contains_key(session_id) {
            return Err(CoreError::SessionNotFound);
        }
        if let Some(subscriptions) = self.subscriptions.get(session_id) {
            for queue in subscriptions {
                queue.lock().unwrap().push_back(event.clone());
            }
        }
        Ok(())
    }

    pub fn cancel_task(&mut self, session_id: &str, task_id: TaskId) -> Result<bool, CoreError> {
        let session = self
            .sessions
            .get(session_id)
            .ok_or(CoreError::SessionNotFound)?;
        let mut tasks = session.tasks.lock().unwrap();
        let task = tasks
            .iter_mut()
            .find(|task| task.id == task_id)
            .ok_or(CoreError::TaskNotFound)?;
        if task.state == TaskState::Cancelled {
            return Ok(false);
        }
        task.state = TaskState::Cancelled;
        self.cancelled.insert((session_id.to_owned(), task_id));
        drop(tasks);
        self.publish(session_id, SessionEvent::TaskCancelled { task_id })?;
        Ok(true)
    }
}
