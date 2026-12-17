use super::*;
pub(super) fn publish(spec: &McpDaemonSpec) -> Result<McpDaemonState, String> {
    let state = McpDaemonState {
        pid: std::process::id(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        started_at_unix_ms: Some(now_unix_ms()),
        endpoint: spec.endpoint.clone(),
        repository_fingerprint: spec.repository_fingerprint.clone(),
        service_id: spec.service_id.clone(),
        control_token: rotating_control_token(spec),
    };
    write_private_state(&spec.state_path(), &state)
        .map_err(|error| record_daemon_failure_message(spec, "state_publish", error))?;
    Ok(state)
}
