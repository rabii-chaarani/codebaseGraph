use super::*;
use std::{fs, path::Path};
pub(in crate::adapters::mcp::daemon) fn read_daemon_state(
    path: &Path,
) -> Result<McpDaemonState, String> {
    let text = fs::read_to_string(path)
        .map_err(|error| format!("failed to read daemon state {}: {error}", path.display()))?;
    serde_json::from_str(&text)
        .map_err(|error| format!("failed to decode daemon state {}: {error}", path.display()))
}

pub(in crate::adapters::mcp::daemon) fn read_daemon_failure(
    path: &Path,
) -> Result<McpDaemonFailure, String> {
    let text = fs::read_to_string(path)
        .map_err(|error| format!("failed to read daemon failure {}: {error}", path.display()))?;
    serde_json::from_str(&text).map_err(|error| {
        format!(
            "failed to decode daemon failure {}: {error}",
            path.display()
        )
    })
}
