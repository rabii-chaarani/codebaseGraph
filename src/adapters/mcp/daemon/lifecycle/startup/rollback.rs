use super::*;
pub(super) fn timeout(
    spec: &McpDaemonSpec,
    service: &PlatformService,
    attempt_started_at: u64,
    verification_error: Option<String>,
) -> String {
    let message = format!(
        "managed MCP daemon {} did not become healthy within {} seconds",
        spec.service_id,
        START_TIMEOUT.as_secs()
    );
    let message = match verification_error {
        Some(error) => format!("{message}: last MCP verification error: {error}"),
        None => message,
    };
    record_service_failure_if_newer(spec, attempt_started_at, "service_health_timeout", &message);
    let message = append_latest_failure(spec, message, attempt_started_at);
    rollback(service, message)
}
pub(super) fn rollback(service: &PlatformService, message: String) -> String {
    let cleanup_error = service.stop(true).err();
    let _ = fs::remove_file(service.manifest_path());
    rollback_message(message, cleanup_error)
}
pub(in crate::adapters::mcp::daemon) fn rollback_message(
    message: String,
    cleanup_error: Option<String>,
) -> String {
    match cleanup_error {
        Some(error) => format!("{message}; additionally failed to roll back the service: {error}"),
        None => message,
    }
}
