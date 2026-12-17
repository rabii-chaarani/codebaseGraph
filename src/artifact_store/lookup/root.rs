use super::*;
pub(super) fn ensure_artifact_root(root: &std::path::Path) -> Result<(), NativeError> {
    if !root.exists() {
        return Ok(());
    }
    let metadata = fs::symlink_metadata(root)?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err(NativeError::InvalidInput(format!(
            "artifact root must be a real directory: {}",
            root.display()
        )));
    }
    Ok(())
}
