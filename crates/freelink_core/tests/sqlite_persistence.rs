use freelink_core::model::{
    DataPath, DataPathKind, DataPathObservation, Device, SessionRecord, TaskRecord,
};
use freelink_core::persistence::{PersistenceError, SqliteStore};
use freelink_core::store::Store;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_database_path() -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "freelink-persistence-{}-{}.sqlite",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

#[test]
fn sqlite_round_trip_preserves_versioned_snapshot_without_secret() {
    let path = temp_database_path();
    let database = SqliteStore::open(&path).unwrap();
    let mut store = Store::new();
    let device = store.add_device(Device::new("desktop-a".into(), "Windows".into()));
    let session = store.open_session(SessionRecord::new(device.id));
    store.add_task(TaskRecord::new(session.id.clone(), "task-1".into()));
    let mut observation = DataPathObservation::new("task-1".into(), 100);
    observation
        .record(DataPath::sent(
            DataPathKind::CloudProvider,
            "provider.example".into(),
            vec!["transcript.text".into()],
        ))
        .unwrap();
    observation.stop(200).unwrap();
    store.record_path_observation(observation).unwrap();

    database.save_store(&store).unwrap();
    drop(database);
    let reopened = SqliteStore::open(&path).unwrap();
    let snapshot = reopened.load_snapshot().unwrap();
    assert_eq!(snapshot["schema_version"], 1);
    assert_eq!(snapshot["tasks"][0]["id"], "task-task-1");
    assert!(!snapshot.to_string().contains("private-token"));
    let _ = std::fs::remove_file(path);
}

#[test]
fn sqlite_rejects_future_schema_without_overwriting_existing_data() {
    let path = temp_database_path();
    let database = SqliteStore::open(&path).unwrap();
    database
        .save_snapshot(&serde_json::json!({"schema_version": 1, "tasks": []}))
        .unwrap();
    assert_eq!(
        database.save_snapshot(&serde_json::json!({"schema_version": 2})),
        Err(PersistenceError::UnsupportedSchema)
    );
    assert_eq!(database.load_snapshot().unwrap()["schema_version"], 1);
    let _ = std::fs::remove_file(path);
}

#[test]
fn cleanup_removes_only_requested_task_and_path_observation() {
    let path = temp_database_path();
    let database = SqliteStore::open(&path).unwrap();
    database
        .save_snapshot(&serde_json::json!({
            "schema_version": 1,
            "devices": [],
            "sessions": [],
            "tasks": [{"id": "task-1"}, {"id": "task-2"}],
            "audit_events": [],
            "path_observations": [{"task_id": "task-1"}, {"task_id": "task-2"}]
        }))
        .unwrap();
    assert!(database.cleanup_task("task-1").unwrap());
    let snapshot = database.load_snapshot().unwrap();
    assert_eq!(snapshot["tasks"].as_array().unwrap().len(), 1);
    assert_eq!(snapshot["tasks"][0]["id"], "task-2");
    assert_eq!(snapshot["path_observations"].as_array().unwrap().len(), 1);
    assert_eq!(snapshot["path_observations"][0]["task_id"], "task-2");
    assert!(!database.cleanup_task("missing").unwrap());
    let _ = std::fs::remove_file(path);
}
