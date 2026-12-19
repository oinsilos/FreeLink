use std::fs;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ArtifactCleanupError {
    #[error("invalid task id")]
    InvalidTaskId,
    #[error("artifact cleanup I/O error")]
    Io,
}

const ARTIFACT_AREAS: [&str; 3] = ["cache", "media", "temp"];

pub fn cleanup_task_artifacts(root: &Path, task_id: &str) -> Result<bool, ArtifactCleanupError> {
    validate_task_id(task_id)?;
    let mut removed = false;
    for area in ARTIFACT_AREAS {
        let area_path = root.join(area);
        match fs::symlink_metadata(&area_path) {
            Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => {
                return Err(ArtifactCleanupError::Io);
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err(ArtifactCleanupError::Io),
        }
        let path = area_path.join(task_id);
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => {
                return Err(ArtifactCleanupError::Io);
            }
            Ok(_) => {
                fs::remove_dir_all(&path).map_err(|_| ArtifactCleanupError::Io)?;
                removed = true;
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err(ArtifactCleanupError::Io),
        }
    }
    Ok(removed)
}

fn validate_task_id(task_id: &str) -> Result<(), ArtifactCleanupError> {
    if task_id.is_empty()
        || task_id == "."
        || task_id == ".."
        || task_id.contains('/')
        || task_id.contains('\\')
        || task_id.contains('\0')
    {
        return Err(ArtifactCleanupError::InvalidTaskId);
    }
    Ok(())
}
