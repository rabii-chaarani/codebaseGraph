use super::*;
pub(super) fn bounded_child_error(bytes: &[u8]) -> String {
    let start = bytes.len().saturating_sub(MAX_CHILD_ERROR_BYTES);
    String::from_utf8_lossy(&bytes[start..]).trim().to_string()
}

pub(super) fn cleanup_worker_workspace(path: &Path) {
    if path.join(".workspace.binding").exists() {
        return;
    }

    let is_owned_workspace = path
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with("worker-"));
    if is_owned_workspace
        && fs::symlink_metadata(path)
            .ok()
            .is_some_and(|metadata| metadata.is_dir() && !metadata.file_type().is_symlink())
        && process_lifecycle::cleanup_if_inactive(path).unwrap_or(false)
    {
        let _ = fs::remove_dir_all(path);
    }
}
