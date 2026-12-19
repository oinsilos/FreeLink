use freelink_core::api::{SessionEvent, SessionManager, TaskState};

#[test]
fn creates_session_and_subscribes_to_events() {
    let mut manager = SessionManager::new();
    let session = manager.create_session("desktop-a".into());

    assert_eq!(session.peer_id(), "desktop-a");
    assert_eq!(session.state(), TaskState::Ready);
    let subscription = manager
        .subscribe(session.id())
        .expect("session should exist");
    manager.publish(session.id(), SessionEvent::Ready).unwrap();
    assert_eq!(subscription.try_next(), Some(SessionEvent::Ready));
}

#[test]
fn cancelling_task_is_idempotent_and_emits_cancelled_event() {
    let mut manager = SessionManager::new();
    let session = manager.create_session("desktop-a".into());
    let task = session.start_task("dry-run command".into()).unwrap();
    let subscription = manager.subscribe(session.id()).unwrap();

    assert!(manager.cancel_task(session.id(), task).unwrap());
    assert!(!manager.cancel_task(session.id(), task).unwrap());
    assert_eq!(
        subscription.try_next(),
        Some(SessionEvent::TaskCancelled { task_id: task })
    );
}

#[test]
fn serializes_stable_session_snapshot() {
    let mut manager = SessionManager::new();
    let session = manager.create_session("desktop-a".into());
    let json = serde_json::to_string(&session.snapshot()).unwrap();

    assert_eq!(
        json,
        format!(
            r#"{{"id":"{}","peer_id":"desktop-a","state":"ready","tasks":[]}}"#,
            session.id()
        )
    );
}
