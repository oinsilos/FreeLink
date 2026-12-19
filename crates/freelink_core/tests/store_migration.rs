use freelink_core::model::{AuditEvent, Device, LocalDataPolicy, SessionRecord, TaskRecord};
use freelink_core::store::{CURRENT_SCHEMA_VERSION, Store, StoreError};

#[test]
fn schema_snapshot_contains_entities_without_secret_or_raw_media() {
    let mut store = Store::new();
    let device = store.add_device(Device::new("desktop-a".into(), "Windows".into()));
    let session = store.open_session(SessionRecord::new(device.id.clone()));
    store.add_task(TaskRecord::new(session.id.clone(), "preview".into()));
    store.record_audit(AuditEvent::task_created(
        session.id.clone(),
        "preview".into(),
    ));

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
fn migration_rejects_future_schema_and_accepts_current() {
    let store = Store::new();
    assert_eq!(
        store.load_snapshot(serde_json::json!({"schema_version": CURRENT_SCHEMA_VERSION})),
        Ok(())
    );
    assert_eq!(
        store.load_snapshot(serde_json::json!({"schema_version": CURRENT_SCHEMA_VERSION + 1})),
        Err(StoreError::UnsupportedSchema)
    );
}

#[test]
fn default_policy_does_not_keep_raw_media() {
    let policy = LocalDataPolicy::default();
    assert!(!policy.retain_raw_audio);
    assert!(!policy.retain_fullscreen_screenshots);
}
