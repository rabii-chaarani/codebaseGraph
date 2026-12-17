use super::*;
pub(super) fn ensure_targets_absent(database_path: &Path) -> Result<(), NativeError> {
    for suffix in SIDECAR_SUFFIXES {
        let path = sidecar_path(database_path, suffix);
        if path.exists() {
            return Err(NativeError::InvalidInput(format!(
                "search sidecar target already exists: {}",
                path.display()
            )));
        }
    }
    Ok(())
}
