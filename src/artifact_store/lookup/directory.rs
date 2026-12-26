use super::*;
pub(super) fn directory(entry: &fs::DirEntry) -> Result<bool, NativeError> {
    let kind = entry.file_type()?;
    if kind.is_symlink() {
        return Err(NativeError::InvalidInput(format!(
            "refusing to inspect symlinked artifact path {}",
            entry.path().display()
        )));
    }
    Ok(kind.is_dir())
}
pub(super) fn matches_prefix(key: &str, prefix: &str) -> bool {
    validate_artifact_key(key).is_ok() && key.starts_with(prefix)
}
