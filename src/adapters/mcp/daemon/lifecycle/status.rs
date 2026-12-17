use super::*;
use serde_json::json;
use service::{status::PlatformServiceStatus, PlatformService};
use state::*;
mod observe;
mod platform;
mod recommendation;
pub(crate) fn status_mcp_daemon(options: &McpDaemonOptions) -> Result<serde_json::Value, String> {
    let spec = McpDaemonSpec::from_options(options)?;
    let service = PlatformService::for_spec(&spec)?;
    let (state_present, state, read_error) = observe::read(&spec);
    let (running, health_error) = observe::health(state.as_ref());
    let service_status = platform::inspect(&service, &spec, running);
    let latest_failure = read_daemon_failure(&spec.failure_path()).ok();
    let daemon_state = details(
        state_present,
        running,
        state.as_ref(),
        read_error,
        health_error,
    );
    Ok(report(
        &spec,
        &service,
        state.as_ref(),
        running,
        service_status,
        latest_failure,
        daemon_state,
    ))
}
fn report(
    spec: &McpDaemonSpec,
    service: &PlatformService,
    state: Option<&McpDaemonState>,
    running: bool,
    service_status: PlatformServiceStatus,
    latest_failure: Option<McpDaemonFailure>,
    daemon_state: serde_json::Value,
) -> serde_json::Value {
    let mismatch = state.map(|s| s.version != env!("CARGO_PKG_VERSION"));
    json!({
        "running": running,
        "pid": state.as_ref().map(|state| state.pid),
        "endpoint": state.as_ref().map(|state| state.endpoint.clone()).unwrap_or_else(|| spec.endpoint.clone()),
        "service_id": spec.service_id,
        "repository_fingerprint": spec.repository_fingerprint,
        "state_path": spec.state_path(),
        "managed_service_installed": service.manifest_path().exists(),
        "service_manifest": service.manifest_path(),
        "controller_version": env!("CARGO_PKG_VERSION"),
        "runtime_version": state.filter(|_|running).map(|s|&s.version),
        "version_mismatch": mismatch,
        "daemon_state": daemon_state,
        "service": service_status,
        "latest_failure": latest_failure,
        "recovered": recovered(running, state.and_then(|s| s.started_at_unix_ms), latest_failure.as_ref().map(|f| f.recorded_at_unix_ms)),
        "recommended_action": recommendation::action(spec, running, mismatch, &service_status),
    })
}

pub(in crate::adapters::mcp::daemon) fn recovered(
    running: bool,
    started: Option<u64>,
    failure: Option<u64>,
) -> Option<bool> {
    started
        .zip(failure)
        .map(|(start, fail)| running && start >= fail)
}

fn details(
    state_present: bool,
    running: bool,
    state: Option<&McpDaemonState>,
    read_error: Option<String>,
    health_error: Option<String>,
) -> serde_json::Value {
    json!({
        "present": state_present,
        "healthy": running,
        "pid": state.as_ref().map(|state| state.pid),
        "version": state.as_ref().map(|state| state.version.clone()),
        "started_at_unix_ms": state.as_ref().and_then(|state| state.started_at_unix_ms),
        "read_error": read_error,
        "health_error": health_error,
    })
}
