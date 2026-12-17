use super::super::{state::McpDaemonState, CONTROL_HEADER, DAEMON_SHUTDOWN_PATH};
use super::{endpoint_port, json, server::probe_daemon_endpoint, transport::http_json_request};
pub(in crate::adapters::mcp::daemon) fn probe_health(
    state: &McpDaemonState,
) -> Result<serde_json::Value, String> {
    let health = probe_daemon_endpoint(&state.endpoint)?;
    if health.get("server").and_then(serde_json::Value::as_str) != Some("codebase-graph")
        || health.get("pid").and_then(serde_json::Value::as_u64) != Some(u64::from(state.pid))
        || health
            .get("repository_fingerprint")
            .and_then(serde_json::Value::as_str)
            != Some(state.repository_fingerprint.as_str())
        || health.get("service_id").and_then(serde_json::Value::as_str)
            != Some(state.service_id.as_str())
    {
        return Err("daemon health identity does not match persisted state".to_string());
    }
    Ok(health)
}

pub(in crate::adapters::mcp::daemon) fn request_shutdown(
    state: &McpDaemonState,
) -> Result<(), String> {
    let port =
        endpoint_port(&state.endpoint).ok_or_else(|| "invalid daemon endpoint URL".to_string())?;
    http_json_request(
        port,
        "POST",
        DAEMON_SHUTDOWN_PATH,
        &[(CONTROL_HEADER, state.control_token.as_str())],
        Some(&json!({})),
    )?;
    Ok(())
}
