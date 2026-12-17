use super::*;
pub(crate) fn start_mcp_daemon(options: &McpDaemonOptions) -> Result<serde_json::Value, String> {
    let spec = McpDaemonSpec::from_options(options)?;
    let _provision_lock = provision(&spec)?;
    let service = PlatformService::for_spec(&spec)?;
    let attempt_started_at = now_unix_ms();
    let previous = read_daemon_state(&spec.state_path()).ok();
    let healthy = previous
        .as_ref()
        .filter(|state| probe_health(state).is_ok())
        .cloned();
    let service_status = service.inspect();
    let reasons =
        reconciliation_reasons(&spec, previous.as_ref(), healthy.is_some(), &service_status)?;
    if let Some(state) = healthy.as_ref() {
        if reasons.is_empty() {
            return unchanged(&spec, state);
        }
        stop_mcp_daemon_inner(&spec, false)?;
    }
    install(&spec, &service, attempt_started_at)?;
    wait_for_daemon(&spec)
        .map(|state| started(&state, &service, healthy.is_some(), reasons))
        .map_err(|error| timeout(&spec, &service, attempt_started_at, error))
}
