use super::*;
use crate::storage::atomic::write_json_atomically;
use std::fs::{self, File, OpenOptions};
use std::path::Path;

pub(in crate::adapters::mcp::daemon) fn write_private_state(
    path: &Path,
    state: &McpDaemonState,
) -> Result<(), String> {
    let value = serde_json::to_value(state).map_err(|error| error.to_string())?;
    write_json_atomically(path, &value)
        .map_err(|error| format!("failed to write daemon state {}: {error}", path.display()))?;
    set_private_permissions(path)?;
    Ok(())
}

pub(in crate::adapters::mcp::daemon) fn open_private_file(path: &Path) -> Result<File, String> {
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path)
        .map_err(|error| format!("failed to open daemon lock {}: {error}", path.display()))?;
    set_private_permissions(path)?;
    Ok(file)
}

#[cfg(unix)]
pub(in crate::adapters::mcp::daemon::state) fn set_private_permissions(
    path: &Path,
) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))
        .map_err(|error| format!("failed to protect daemon state {}: {error}", path.display()))
}

#[cfg(not(unix))]
pub(in crate::adapters::mcp::daemon::state) fn set_private_permissions(
    _path: &Path,
) -> Result<(), String> {
    Ok(())
}
