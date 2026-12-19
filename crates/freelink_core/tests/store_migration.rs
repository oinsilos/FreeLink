use freelink_core::model::{AuditEvent, Device, LocalDataPolicy, SessionRecord, TaskRecord};
use freelink_core::store::{CURRENT_SCHEMA_VERSION, Store, StoreError};

#[test]
fn store_rejects_opening_session_for_unknown_device() {
    let mut store = Store::new();
    assert_eq!(
        store
            .open_session(SessionRecord::new("device-missing".into()))
            .map(|_| ()),
        Err(StoreError::InvalidSnapshot)
    );
}

#[test]
fn store_rejects_adding_task_for_unknown_session() {
    let mut store = Store::new();
    assert_eq!(
        store
            .add_task(TaskRecord::new("session-missing".into(), "orphan".into()))
            .map(|_| ()),
        Err(StoreError::InvalidSnapshot)
    );
}

#[test]
fn store_rejects_audit_for_unknown_session() {
    let mut store = Store::new();
    assert_eq!(
        store.record_audit(AuditEvent::task_created(
            "session-missing".into(),
            "orphan".into()
        )),
        Err(StoreError::InvalidSnapshot)
    );
}

#[test]
fn store_rejects_path_observation_for_unknown_task() {
    let mut store = Store::new();
    let mut observation = freelink_core::model::DataPathObservation::new("task-missing".into(), 1);
    observation.stop(2).unwrap();
    assert_eq!(
        store.record_path_observation(observation),
        Err(StoreError::InvalidSnapshot)
    );
}

#[test]
fn schema_snapshot_contains_entities_without_secret_or_raw_media() {
    let mut store = Store::new();
    let device = store.add_device(Device::new("desktop-a".into(), "Windows".into()));
    let session = store
        .open_session(SessionRecord::new(device.id.clone()))
        .unwrap();
    store
        .add_task(TaskRecord::new(session.id.clone(), "preview".into()))
        .unwrap();
    store
        .record_audit(AuditEvent::task_created(
            session.id.clone(),
            "preview".into(),
        ))
        .unwrap();

    let snapshot = store.snapshot_json().unwrap();
    assert_eq!(snapshot["schema_version"], CURRENT_SCHEMA_VERSION);
    assert_eq!(snapshot["devices"][0]["name"], "desktop-a");
    assert!(snapshot["sessions"][0].get("secret").is_none());
    assert!(snapshot["tasks"][0].get("raw_audio").is_none());
    assert!(snapshot["tasks"][0].get("fullscreen_screenshot").is_none());
}

#[test]
fn audit_event_redacts_sensitive_values() {
    let event = AuditEvent::provider_call(
        "session-1".into(),
        "https://provider.invalid".into(),
        "secret-token".into(),
        "screen text".into(),
    );
    let json = serde_json::to_value(event).unwrap();

    assert_eq!(json["provider"], "https://provider.invalid");
    assert!(json.get("token").is_none());
    assert!(json.get("screen_text").is_none());
    assert_eq!(json["redacted"], true);
}

#[test]
fn migrates_schema_zero_to_current_snapshot() {
    let mut store = Store::new();
    let snapshot = serde_json::json!({
        "schema_version": 0,
        "devices": [],
        "sessions": [],
        "tasks": [],
        "audit_events": []
    });
    store.load_snapshot(snapshot).unwrap();
    assert_eq!(
        store.snapshot_json().unwrap()["schema_version"],
        CURRENT_SCHEMA_VERSION
    );
    assert_eq!(
        store.snapshot_json().unwrap()["path_observations"],
        serde_json::json!([])
    );
}

#[test]
fn migration_rejects_unknown_schema_zero_shape() {
    let mut store = Store::new();
    let snapshot = serde_json::json!({"schema_version": 0, "devices": []});
    assert_eq!(
        store.load_snapshot(snapshot),
        Err(StoreError::InvalidSnapshot)
    );
}

#[test]
fn migration_rejects_future_schema_and_accepts_current() {
    let mut store = Store::new();
    let snapshot = store.snapshot_json().unwrap();
    assert_eq!(store.load_snapshot(snapshot), Ok(()));
    assert_eq!(
        store.load_snapshot(serde_json::json!({"schema_version": CURRENT_SCHEMA_VERSION + 1})),
        Err(StoreError::UnsupportedSchema)
    );
}

#[test]
fn snapshot_restores_entities_and_replaces_previous_state() {
    let mut source = Store::new();
    let device = source.add_device(Device::new("restored".into(), "Windows".into()));
    let session = source.open_session(SessionRecord::new(device.id)).unwrap();
    source
        .add_task(TaskRecord::new(session.id.clone(), "resume".into()))
        .unwrap();
    source
        .record_audit(AuditEvent::task_created(session.id, "resume".into()))
        .unwrap();
    let snapshot = source.snapshot_json().unwrap();
    let mut restored = Store::new();
    restored.add_device(Device::new("obsolete".into(), "Linux".into()));
    restored.load_snapshot(snapshot.clone()).unwrap();
    assert_eq!(restored.snapshot_json().unwrap(), snapshot);
}

#[test]
fn invalid_snapshot_preserves_existing_state() {
    let mut store = Store::new();
    store.add_device(Device::new("keep".into(), "Windows".into()));
    let before = store.snapshot_json().unwrap();
    let mut broken = before.clone();
    broken["tasks"] = serde_json::json!([{"id": "incomplete"}]);
    assert_eq!(
        store.load_snapshot(broken),
        Err(StoreError::InvalidSnapshot)
    );
    assert_eq!(store.snapshot_json().unwrap(), before);
}

#[test]
fn snapshot_rejects_sessions_with_missing_devices() {
    let mut store = Store::new();
    let mut snapshot = store.snapshot_json().unwrap();
    snapshot["sessions"] = serde_json::json!([{
        "id": "session-missing",
        "device_id": "device-missing"
    }]);
    assert_eq!(
        store.load_snapshot(snapshot),
        Err(StoreError::InvalidSnapshot)
    );
}

#[test]
fn snapshot_rejects_tasks_with_missing_sessions() {
    let mut store = Store::new();
    let mut snapshot = store.snapshot_json().unwrap();
    snapshot["tasks"] = serde_json::json!([{
        "id": "task-orphan",
        "session_id": "session-missing",
        "title": "orphan"
    }]);
    assert_eq!(
        store.load_snapshot(snapshot),
        Err(StoreError::InvalidSnapshot)
    );
}

#[test]
fn snapshot_rejects_audits_with_missing_sessions() {
    let mut store = Store::new();
    let mut snapshot = store.snapshot_json().unwrap();
    snapshot["audit_events"] = serde_json::json!([{
        "id": "audit-orphan",
        "session_id": "session-missing",
        "kind": "task.created",
        "provider": null,
        "redacted": false
    }]);
    assert_eq!(
        store.load_snapshot(snapshot),
        Err(StoreError::InvalidSnapshot)
    );
}

#[test]
fn snapshot_rejects_path_observations_with_missing_tasks() {
    let mut store = Store::new();
    let mut snapshot = store.snapshot_json().unwrap();
    snapshot["path_observations"] = serde_json::json!([{
        "task_id": "task-missing", "started_at": 100, "stopped_at": 200, "paths": []
    }]);
    assert_eq!(
        store.load_snapshot(snapshot),
        Err(StoreError::InvalidSnapshot)
    );
}

#[test]
fn snapshot_rejects_duplicate_entity_ids() {
    let mut store = Store::new();
    let mut snapshot = store.snapshot_json().unwrap();
    let device = serde_json::to_value(Device::new("duplicate".into(), "Windows".into())).unwrap();
    snapshot["devices"] = serde_json::json!([device, device]);
    assert_eq!(
        store.load_snapshot(snapshot),
        Err(StoreError::InvalidSnapshot)
    );
}

#[test]
fn snapshot_rejects_unfinished_observations() {
    let mut store = Store::new();
    let mut snapshot = store.snapshot_json().unwrap();
    snapshot["path_observations"] = serde_json::json!([{
        "task_id": "task-1", "started_at": 100, "stopped_at": null, "paths": []
    }]);
    assert_eq!(
        store.load_snapshot(snapshot),
        Err(StoreError::InvalidSnapshot)
    );
}

#[test]
fn default_policy_does_not_keep_raw_media() {
    let policy = LocalDataPolicy::default();
    assert!(!policy.retain_raw_audio);
    assert!(!policy.retain_fullscreen_screenshots);
}
