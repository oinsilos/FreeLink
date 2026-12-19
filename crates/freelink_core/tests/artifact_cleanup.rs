use freelink_core::artifact_cleanup::{ArtifactCleanupError, cleanup_task_artifacts};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_root() -> std::path::PathBuf {
    static ROOT_SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let root = std::env::temp_dir().join(format!(
        "freelink-artifacts-{}-{}-{}",
        std::process::id(),
        ROOT_SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&root).unwrap();
    root
}

fn create_artifact(root: &std::path::Path, area: &str, task_id: &str, name: &str) {
    let path = root.join(area).join(task_id);
    fs::create_dir_all(&path).unwrap();
    fs::write(path.join(name), b"temporary content").unwrap();
}

#[test]
fn cleanup_removes_only_known_artifact_directories_for_task() {
    let root = temp_root();
    create_artifact(&root, "cache", "task-1", "cache.bin");
    create_artifact(&root, "media", "task-1", "audio.raw");
    create_artifact(&root, "temp", "task-1", "screen.png");
    create_artifact(&root, "cache", "task-2", "keep.bin");
    fs::create_dir_all(root.join("other").join("task-1")).unwrap();
    fs::write(root.join("other").join("task-1").join("keep.txt"), b"keep").unwrap();

    assert!(cleanup_task_artifacts(&root, "task-1").unwrap());
    assert!(!root.join("cache/task-1").exists());
    assert!(!root.join("media/task-1").exists());
    assert!(!root.join("temp/task-1").exists());
    assert!(root.join("cache/task-2/keep.bin").exists());
    assert!(root.join("other/task-1/keep.txt").exists());

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn cleanup_is_idempotent_when_task_has_no_artifacts() {
    let root = temp_root();
    assert!(!cleanup_task_artifacts(&root, "missing").unwrap());
    assert!(!cleanup_task_artifacts(&root, "missing").unwrap());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn cleanup_rejects_task_ids_that_escape_root() {
    let root = temp_root();
    for task_id in ["", ".", "..", "task/../other", "task\\other", "task\0id"] {
        assert_eq!(
            cleanup_task_artifacts(&root, task_id),
            Err(ArtifactCleanupError::InvalidTaskId)
        );
    }
    fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn cleanup_rejects_symlinked_artifact_area() {
    let root = temp_root();
    let outside = temp_root();
    std::os::unix::fs::symlink(&outside, root.join("cache")).unwrap();
    assert_eq!(
        cleanup_task_artifacts(&root, "task-1"),
        Err(ArtifactCleanupError::Io)
    );
    fs::remove_dir_all(root).unwrap();
    fs::remove_dir_all(outside).unwrap();
}

#[test]
fn cleanup_reports_filesystem_errors_without_removing_unrelated_data() {
    let root = temp_root();
    fs::create_dir_all(root.join("cache")).unwrap();
    fs::write(root.join("cache/task-1"), b"blocking file").unwrap();
    assert_eq!(
        cleanup_task_artifacts(&root, "task-1"),
        Err(ArtifactCleanupError::Io)
    );
    assert!(root.join("cache").is_dir());
    fs::remove_dir_all(root).unwrap();
}
