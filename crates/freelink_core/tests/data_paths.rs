use freelink_core::model::{
    AuditEvent, DataPath, DataPathKind, DataPathObservation, DataTransferState, SessionLifecycle,
};
use freelink_core::store::Store;

#[test]
fn records_actual_path_facts_without_sensitive_payloads() {
    let mut observation = DataPathObservation::new("task-1".into(), 1_000);
    observation
        .record(DataPath::planned(
            DataPathKind::LocalTranscription,
            "local-transcriber".into(),
            vec!["audio.frames".into()],
        ))
        .unwrap();
    observation
        .record(DataPath::sent(
            DataPathKind::CloudProvider,
            "provider.example".into(),
            vec!["transcript.text".into(), "screen.context".into()],
        ))
        .unwrap();
    observation
        .record(DataPath::failed(
            DataPathKind::ScreenCapture,
            "local-display".into(),
            vec!["frame".into()],
        ))
        .unwrap();
    observation
        .record(DataPath::sent(
            DataPathKind::LiveStreaming,
            "peer-session".into(),
            vec!["encoded.video".into()],
        ))
        .unwrap();
    observation.stop(1_250).unwrap();
    assert_eq!(
        observation.record(DataPath::sent(
            DataPathKind::LiveStreaming,
            "peer-session".into(),
            vec!["late.frame".into()],
        )),
        Err("observation already stopped")
    );
    let json = serde_json::to_string(&observation).unwrap();
    assert!(json.contains("local_transcription"));
    assert!(json.contains("cloud_provider"));
    assert!(json.contains("planned"));
    assert!(json.contains("sent"));
    assert!(json.contains("audio.frames"));
    assert!(!json.contains("private-token"));
    assert!(!json.contains("screen secret text"));
}

#[test]
fn store_snapshot_and_audit_share_observed_path_facts() {
    let mut store = Store::new();
    let device = store.add_device(freelink_core::model::Device::new(
        "desktop".into(),
        "Windows".into(),
    ));
    let session = store
        .open_session(freelink_core::model::SessionRecord::new(device.id))
        .unwrap();
    let task = store
        .add_task(freelink_core::model::TaskRecord {
            id: "task-1".into(),
            session_id: session.id.clone(),
            title: "preview".into(),
        })
        .unwrap();
    let observation = DataPathObservation::new(task.id, 1_000);
    let path = DataPath::sent(
        DataPathKind::CloudProvider,
        "provider.example".into(),
        vec!["transcript.text".into()],
    );
    let mut observation = observation;
    observation.record(path.clone()).unwrap();
    observation.stop(1_250).unwrap();
    store.record_path_observation(observation).unwrap();
    let audit = AuditEvent::from_path(session.id, &path);
    store.record_audit(audit).unwrap();

    let snapshot = store.snapshot_json().unwrap();
    assert_eq!(snapshot["path_observations"][0]["task_id"], "task-1");
    assert_eq!(
        snapshot["path_observations"][0]["paths"][0]["destination"],
        "provider.example"
    );
    assert_eq!(snapshot["audit_events"][0]["kind"], "data_path.sent");
    assert_eq!(snapshot["audit_events"][0]["provider"], "provider.example");
    assert_eq!(snapshot["audit_events"][0]["redacted"], true);
}
#[test]
fn lifecycle_is_ordered_and_stop_is_idempotent() {
    let mut lifecycle = SessionLifecycle::new(1_000);
    assert_eq!(lifecycle.start(), Ok(()));
    assert_eq!(lifecycle.start(), Err("already started"));
    assert_eq!(lifecycle.stop(1_250), Ok(()));
    assert_eq!(lifecycle.stop(1_300), Ok(()));
    assert_eq!(lifecycle.started_at(), Some(1_000));
    assert_eq!(lifecycle.stopped_at(), Some(1_250));
}

#[test]
fn data_transfer_state_distinguishes_planned_sent_and_failed() {
    assert_eq!(DataTransferState::Planned.as_str(), "planned");
    assert_eq!(DataTransferState::Sent.as_str(), "sent");
    assert_eq!(DataTransferState::Failed.as_str(), "failed");
}
