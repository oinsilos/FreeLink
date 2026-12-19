use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum TransportError {
    #[error("transport receive timed out")]
    Timeout,
    #[error("transport is closed")]
    Closed,
    #[error("WebSocket transport requires a loopback host")]
    NonLoopback,
}

pub trait Transport {
    fn send_text(&mut self, text: String) -> Result<(), TransportError>;
    fn recv(&mut self, timeout: Duration) -> Result<Option<String>, TransportError>;
    fn close(&mut self);
}

#[derive(Clone)]
pub struct MemTransport {
    inbox: Arc<Mutex<VecDeque<String>>>,
    peer_inbox: Arc<Mutex<VecDeque<String>>>,
    peer_closed: Arc<Mutex<bool>>,
    closed: Arc<Mutex<bool>>,
}

pub fn mem_pair() -> (MemTransport, MemTransport) {
    let left_inbox = Arc::new(Mutex::new(VecDeque::new()));
    let right_inbox = Arc::new(Mutex::new(VecDeque::new()));
    let left_closed = Arc::new(Mutex::new(false));
    let right_closed = Arc::new(Mutex::new(false));
    (
        MemTransport {
            inbox: left_inbox.clone(),
            peer_inbox: right_inbox.clone(),
            peer_closed: right_closed.clone(),
            closed: left_closed.clone(),
        },
        MemTransport {
            inbox: right_inbox,
            peer_inbox: left_inbox,
            peer_closed: left_closed,
            closed: right_closed,
        },
    )
}

impl Transport for MemTransport {
    fn send_text(&mut self, text: String) -> Result<(), TransportError> {
        if *self.closed.lock().unwrap() || *self.peer_closed.lock().unwrap() {
            return Err(TransportError::Closed);
        }
        self.peer_inbox.lock().unwrap().push_back(text);
        Ok(())
    }

    fn recv(&mut self, timeout: Duration) -> Result<Option<String>, TransportError> {
        let deadline = Instant::now() + timeout;
        loop {
            if let Some(message) = self.inbox.lock().unwrap().pop_front() {
                return Ok(Some(message));
            }
            if *self.peer_closed.lock().unwrap() {
                return Ok(None);
            }
            if Instant::now() >= deadline {
                return Err(TransportError::Timeout);
            }
            std::thread::yield_now();
        }
    }

    fn close(&mut self) {
        *self.closed.lock().unwrap() = true;
    }
}

impl MemTransport {
    pub fn send_text(&mut self, text: String) -> Result<(), TransportError> {
        <Self as Transport>::send_text(self, text)
    }

    pub fn recv(&mut self, timeout: Duration) -> Result<Option<String>, TransportError> {
        <Self as Transport>::recv(self, timeout)
    }

    pub fn close(&mut self) {
        <Self as Transport>::close(self)
    }
}
