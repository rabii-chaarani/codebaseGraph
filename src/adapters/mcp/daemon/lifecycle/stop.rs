use super::*;

use serde_json::json;
use service::PlatformService;
use state::*;
pub(crate) fn stop_mcp_daemon(
    options: &McpDaemonOptions,
    remove_service: bool,
) -> Result<serde_json::Value, String> {
    let spec = McpDaemonSpec::from_options(options)?;
    stop_mcp_daemon_inner(&spec, remove_service)
}

pub(super) fn stop_mcp_daemon_inner(
    spec: &McpDaemonSpec,
    remove_service: bool,
) -> Result<serde_json::Value, String> {
    let previous = read_daemon_state(&spec.state_path()).ok();
    let verified_owner = termination::request(previous.as_ref());
    let service = PlatformService::for_spec(spec)?;
    let service_error = service.stop(remove_service).err();
    if let Some(state) = previous.as_ref() {
        if verified_owner {
            termination::stop_owned(state.pid)?;
        } else if let Some(error) = service_error.as_ref() {
            return Err(error.clone());
        }
        remove_state_if_owned(&spec.state_path(), state.pid);
    }
    remove_stale_daemon_state(spec);
    if let Some(error) = service_error {
        return Err(error);
    }
    Ok(stopped(spec, previous.is_some(), remove_service))
}
fn stopped(spec: &McpDaemonSpec, present: bool, remove_service: bool) -> serde_json::Value {
    json!({
        "action": if present { "stopped" } else { "unchanged" },
        "running": false,
        "service_removed": remove_service,
        "service_id": spec.service_id,
        "endpoint": spec.endpoint,
    })
}
