use super::*;
pub(super) fn unchanged(
    spec: &McpDaemonSpec,
    state: &McpDaemonState,
) -> Result<serde_json::Value, String> {
    verify_daemon_endpoint_with_root(
        &state.endpoint,
        Some(&spec.repository_fingerprint),
        Some(&spec.repo_root),
    )?;
    Ok(json!({
        "action": "unchanged",
        "running": true,
        "pid": state.pid,
        "endpoint": state.endpoint,
        "service_id": state.service_id,
        "repository_fingerprint": state.repository_fingerprint,
        "runtime_version": state.version,
        "reasons": [],
    }))
}
pub(super) fn started(
    state: &McpDaemonState,
    service: &PlatformService,
    restarted: bool,
    reasons: Vec<&str>,
) -> serde_json::Value {
    json!({
        "action": if restarted { "restarted" } else { "started" },
        "running": true,
        "pid": state.pid,
        "endpoint": state.endpoint,
        "service_id": state.service_id,
        "repository_fingerprint": state.repository_fingerprint,
        "runtime_version": state.version,
        "reasons": reasons,
        "service_manifest": service.manifest_path(),
    })
}
