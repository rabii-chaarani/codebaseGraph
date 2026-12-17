use super::super::super::McpDaemonSpec;
use super::*;
pub(in crate::adapters::mcp::daemon) fn record_daemon_failure_message(
    spec: &McpDaemonSpec,
    phase: &str,
    message: impl Into<String>,
) -> String {
    let message = message.into();
    match write_daemon_failure(spec, phase, &message) {
        Ok(_) => message,
        Err(error) => format!("{message}; additionally failed to record daemon failure: {error}"),
    }
}

pub(in crate::adapters::mcp::daemon) fn record_service_failure_if_newer(
    spec: &McpDaemonSpec,
    attempt_started_at: u64,
    phase: &str,
    message: &str,
) {
    if read_daemon_failure(&spec.failure_path())
        .ok()
        .is_some_and(|failure| failure.recorded_at_unix_ms >= attempt_started_at)
    {
        return;
    }
    let _ = write_daemon_failure(spec, phase, message);
}

pub(in crate::adapters::mcp::daemon) fn append_latest_failure(
    spec: &McpDaemonSpec,
    message: String,
    attempt_started_at: u64,
) -> String {
    match read_daemon_failure(&spec.failure_path()) {
        Ok(failure) if failure.recorded_at_unix_ms >= attempt_started_at => format!(
            "{message}: latest daemon failure during {}: {}",
            failure.phase, failure.message
        ),
        _ => message,
    }
}
