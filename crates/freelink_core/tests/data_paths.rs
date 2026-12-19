use freelink_core::model::{
    DataPath, DataPathKind, DataPathObservation, DataTransferState, SessionLifecycle,
};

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
