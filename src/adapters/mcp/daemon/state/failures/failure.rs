use super::super::super::McpDaemonSpec;
use super::*;
use crate::storage::atomic::write_json_atomically;
pub(in crate::adapters::mcp::daemon) fn write_daemon_failure(
    spec: &McpDaemonSpec,
    phase: &str,
    message: &str,
) -> Result<McpDaemonFailure, String> {
    let failure = McpDaemonFailure {
        schema_version: DAEMON_FAILURE_SCHEMA_VERSION,
        recorded_at_unix_ms: now_unix_ms(),
        pid: std::process::id(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        repository_fingerprint: spec.repository_fingerprint.clone(),
        service_id: spec.service_id.clone(),
        phase: phase.to_string(),
        message: truncate_utf8(message, MAX_FAILURE_MESSAGE_BYTES),
    };
    let value = serde_json::to_value(&failure).map_err(|error| error.to_string())?;
    write_json_atomically(&spec.failure_path(), &value).map_err(|error| {
        format!(
            "failed to write daemon failure {}: {error}",
            spec.failure_path().display()
        )
    })?;
    set_private_permissions(&spec.failure_path())?;
    Ok(failure)
}
