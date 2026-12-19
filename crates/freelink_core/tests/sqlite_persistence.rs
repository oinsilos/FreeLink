use freelink_core::model::{
    DataPath, DataPathKind, DataPathObservation, Device, SessionRecord, TaskRecord,
};
use freelink_core::persistence::{PersistenceError, SqliteStore};
use freelink_core::store::Store;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static DATABASE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

fn temp_database_path() -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "freelink-persistence-{}-{}-{}.sqlite",
        std::process::id(),
        DATABASE_SEQUENCE.fetch_add(1, Ordering::Relaxed),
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
    let session = store.open_session(SessionRecord::new(device.id)).unwrap();
    let task = store
        .add_task(TaskRecord::new(session.id.clone(), "task-1".into()))
        .unwrap();
    let mut observation = DataPathObservation::new(task.id, 100);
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
    drop(reopened);
    std::fs::remove_file(path).unwrap();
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
    drop(database);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn sqlite_migrates_schema_zero_on_save() {
    let path = temp_database_path();
    let database = SqliteStore::open(&path).unwrap();
    database
        .save_snapshot(&serde_json::json!({
            "schema_version": 0,
            "devices": [],
            "sessions": [],
            "tasks": [],
            "audit_events": []
        }))
        .unwrap();
    assert_eq!(database.load_snapshot().unwrap()["schema_version"], 1);
    drop(database);
    std::fs::remove_file(path).unwrap();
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
    drop(database);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn cleanup_task_also_removes_task_artifacts() {
    let path = temp_database_path();
    let artifact_root = std::env::temp_dir().join(format!(
        "freelink-artifacts-persistence-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(artifact_root.join("cache/task-1")).unwrap();
    std::fs::write(artifact_root.join("cache/task-1/cache.bin"), b"cache").unwrap();
    let database = SqliteStore::open(&path).unwrap();
    database
        .save_snapshot(&serde_json::json!({
            "schema_version": 1,
            "devices": [],
            "sessions": [],
            "tasks": [{"id": "task-1"}],
            "audit_events": [],
            "path_observations": []
        }))
        .unwrap();
    assert!(
        database
            .cleanup_task_with_artifacts("task-1", &artifact_root)
            .unwrap()
    );
    assert!(!artifact_root.join("cache/task-1").exists());
    drop(database);
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir_all(artifact_root).unwrap();
}

#[test]
fn cleanup_task_with_artifacts_reports_artifact_only_changes() {
    let path = temp_database_path();
    let artifact_root = std::env::temp_dir().join(format!(
        "freelink-artifacts-only-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(artifact_root.join("cache/task-1")).unwrap();
    let database = SqliteStore::open(&path).unwrap();
    database
        .save_snapshot(&serde_json::json!({
            "schema_version": 1,
            "devices": [],
            "sessions": [],
            "tasks": [],
            "audit_events": [],
            "path_observations": []
        }))
        .unwrap();
    assert!(
        database
            .cleanup_task_with_artifacts("task-1", &artifact_root)
            .unwrap()
    );
    assert!(!artifact_root.join("cache/task-1").exists());
    drop(database);
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir_all(artifact_root).unwrap();
}

#[test]
fn cleanup_task_with_invalid_id_does_not_change_database() {
    let path = temp_database_path();
    let artifact_root = std::env::temp_dir().join(format!(
        "freelink-artifacts-invalid-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let database = SqliteStore::open(&path).unwrap();
    let original = serde_json::json!({
        "schema_version": 1,
        "devices": [],
        "sessions": [],
        "tasks": [{"id": "task-1"}],
        "audit_events": [],
        "path_observations": []
    });
    database.save_snapshot(&original).unwrap();
    assert_eq!(
        database.cleanup_task_with_artifacts("../task-1", &artifact_root),
        Err(PersistenceError::InvalidSnapshot)
    );
    assert_eq!(database.load_snapshot().unwrap(), original);
    drop(database);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn sqlite_rejects_sensitive_snapshot_fields_without_overwriting_data() {
    let path = temp_database_path();
    let database = SqliteStore::open(&path).unwrap();
    let original = serde_json::json!({"schema_version": 1, "tasks": []});
    database.save_snapshot(&original).unwrap();
    for field in ["token", "screen_text", "raw_audio", "fullscreen_screenshot"] {
        let mut sensitive = original.clone();
        sensitive[field] = serde_json::json!("secret-value");
        assert_eq!(
            database.save_snapshot(&sensitive),
            Err(PersistenceError::InvalidSnapshot)
        );
    }
    assert_eq!(database.load_snapshot().unwrap(), original);
    drop(database);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn sqlite_rejects_sensitive_nested_fields() {
    let path = temp_database_path();
    let database = SqliteStore::open(&path).unwrap();
    let sensitive = serde_json::json!({
        "schema_version": 1,
        "tasks": [{"id": "task-1", "metadata": {"screen_text": "secret"}}]
    });
    assert_eq!(
        database.save_snapshot(&sensitive),
        Err(PersistenceError::InvalidSnapshot)
    );
    drop(database);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn existing_future_snapshot_cannot_be_overwritten() {
    let path = temp_database_path();
    let database = SqliteStore::open(&path).unwrap();
    let external = sqlite::Connection::open(&path).unwrap();
    external
        .execute("INSERT INTO freelink_snapshot VALUES (1, 2, '{\"schema_version\":2}')")
        .unwrap();
    assert_eq!(
        database.save_snapshot(&serde_json::json!({"schema_version": 1})),
        Err(PersistenceError::UnsupportedSchema)
    );
    drop(database);
    drop(external);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn load_rejects_mismatched_json_version() {
    let path = temp_database_path();
    let database = SqliteStore::open(&path).unwrap();
    let external = sqlite::Connection::open(&path).unwrap();
    external
        .execute("INSERT INTO freelink_snapshot VALUES (1, 1, '{\"schema_version\":2}')")
        .unwrap();
    assert_eq!(
        database.load_snapshot(),
        Err(PersistenceError::InvalidSnapshot)
    );
    drop(database);
    drop(external);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn load_rejects_invalid_sql_types_without_panicking() {
    let path = temp_database_path();
    let database = SqliteStore::open(&path).unwrap();
    let external = sqlite::Connection::open(&path).unwrap();
    external
        .execute("INSERT INTO freelink_snapshot VALUES (1, 'broken', X'00')")
        .unwrap();
    assert_eq!(
        database.load_snapshot(),
        Err(PersistenceError::InvalidSnapshot)
    );
    drop(database);
    drop(external);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn load_rejects_sensitive_fields_inserted_by_external_writer() {
    let path = temp_database_path();
    let database = SqliteStore::open(&path).unwrap();
    let external = sqlite::Connection::open(&path).unwrap();
    let mut statement = external
        .prepare("INSERT OR REPLACE INTO freelink_snapshot VALUES (1, 1, ?)")
        .unwrap();
    for field in ["token", "screen_text", "raw_audio", "fullscreen_screenshot"] {
        let mut snapshot = serde_json::json!({"schema_version": 1, "tasks": [{"metadata": {}}]});
        snapshot["tasks"][0]["metadata"][field] = serde_json::json!("sensitive");
        let json = snapshot.to_string();
        statement.bind((1usize, json.as_str())).unwrap();
        assert_eq!(statement.next().unwrap(), sqlite::State::Done);
        assert_eq!(
            database.load_snapshot(),
            Err(PersistenceError::InvalidSnapshot)
        );
        statement.reset().unwrap();
    }
    drop(statement);
    drop(external);
    drop(database);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn failed_commit_preserves_snapshot_and_allows_retry_after_reader_releases_lock() {
    let path = temp_database_path();
    let database = SqliteStore::open(&path).unwrap();
    let original = serde_json::json!({"schema_version": 1, "tasks": []});
    let replacement = serde_json::json!({"schema_version": 1, "tasks": [{"id": "task-next"}]});
    database.save_snapshot(&original).unwrap();
    let reader = sqlite::Connection::open(&path).unwrap();
    reader
        .execute("BEGIN; SELECT * FROM freelink_snapshot")
        .unwrap();

    assert_eq!(
        database.save_snapshot(&replacement),
        Err(PersistenceError::Database)
    );
    assert_eq!(database.load_snapshot().unwrap(), original);
    reader.execute("ROLLBACK").unwrap();
    database.save_snapshot(&replacement).unwrap();
    assert_eq!(database.load_snapshot().unwrap(), replacement);

    drop(reader);
    drop(database);
    let reopened = SqliteStore::open(&path).unwrap();
    assert_eq!(reopened.load_snapshot().unwrap(), replacement);
    drop(reopened);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn failed_read_prepare_rolls_back_transaction() {
    let path = temp_database_path();
    let database = SqliteStore::open(&path).unwrap();
    let external = sqlite::Connection::open(&path).unwrap();
    external
        .execute("ALTER TABLE freelink_snapshot RENAME TO saved_snapshot")
        .unwrap();
    let snapshot = serde_json::json!({"schema_version": 1});
    assert_eq!(
        database.save_snapshot(&snapshot),
        Err(PersistenceError::Database)
    );
    external
        .execute("ALTER TABLE saved_snapshot RENAME TO freelink_snapshot")
        .unwrap();
    database.save_snapshot(&snapshot).unwrap();
    drop(database);
    drop(external);
    std::fs::remove_file(path).unwrap();
}
