use super::super::{process::pid_is_alive, McpDaemonSpec};
use super::*;
pub(in crate::adapters::mcp::daemon) fn validate_daemon_identity(
    spec: &McpDaemonSpec,
    state: &McpDaemonState,
) -> Result<(), String> {
    if state.repository_fingerprint != spec.repository_fingerprint {
        return Err(
            "managed MCP daemon repository fingerprint does not match setup config".to_string(),
        );
    }
    if state.service_id != spec.service_id {
        return Err("managed MCP daemon service identity does not match setup config".to_string());
    }
    Ok(())
}

pub(in crate::adapters::mcp::daemon) fn remove_stale_daemon_state(spec: &McpDaemonSpec) {
    let Ok(state) = read_daemon_state(&spec.state_path()) else {
        return;
    };
    if state.repository_fingerprint == spec.repository_fingerprint
        && state.service_id == spec.service_id
        && !pid_is_alive(state.pid)
    {
        remove_state_if_owned(&spec.state_path(), state.pid);
    }
}
