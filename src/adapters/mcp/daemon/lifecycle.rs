use super::probe::{probe_health, request_shutdown, verify_daemon_endpoint_with_root};
use super::process::{force_stop_process_group, pid_is_alive};
use super::service::status::PlatformServiceStatus;
use super::service::PlatformService;
use super::state::{
    acquire_bounded_lock, append_latest_failure, now_unix_ms, read_daemon_failure,
    read_daemon_state, record_service_failure_if_newer, remove_stale_daemon_state,
    remove_state_if_owned, validate_daemon_identity, McpDaemonState,
};
use super::{McpDaemonOptions, McpDaemonSpec};
use super::{START_TIMEOUT, STOP_TIMEOUT};
use serde_json::json;
use std::fs;
use std::thread;
use std::time::{Duration, Instant};

const DAEMON_SERVICE_LOCK_FILE: &str = "mcp-daemon-service.lock";

pub(crate) fn stop_mcp_daemon(
    options: &McpDaemonOptions,
    remove_service: bool,
) -> Result<serde_json::Value, String> {
    let spec = McpDaemonSpec::from_options(options)?;
    stop_mcp_daemon_inner(&spec, remove_service)
}

fn stop_mcp_daemon_inner(
    spec: &McpDaemonSpec,
    remove_service: bool,
) -> Result<serde_json::Value, String> {
    let previous = read_daemon_state(&spec.state_path()).ok();
    let verified_owner = previous
        .as_ref()
        .is_some_and(|state| probe_health(state).is_ok());
    if let Some(state) = previous.as_ref() {
        if verified_owner {
            let _ = request_shutdown(state);
        }
    }
    let service = PlatformService::for_spec(spec)?;
    let service_error = service.stop(remove_service).err();
    if let Some(state) = previous.as_ref() {
        if verified_owner {
            let deadline = Instant::now() + STOP_TIMEOUT;
            while Instant::now() < deadline && pid_is_alive(state.pid) {
                thread::sleep(Duration::from_millis(50));
            }
            if pid_is_alive(state.pid) {
                force_stop_process_group(state.pid)?;
            }
            let deadline = Instant::now() + STOP_TIMEOUT;
            while Instant::now() < deadline && pid_is_alive(state.pid) {
                thread::sleep(Duration::from_millis(50));
            }
            if pid_is_alive(state.pid) {
                return Err(format!("managed MCP daemon PID {} did not stop", state.pid));
            }
        } else if let Some(error) = service_error.as_ref() {
            return Err(error.clone());
        }
        remove_state_if_owned(&spec.state_path(), state.pid);
    }
    remove_stale_daemon_state(spec);
    if let Some(error) = service_error {
        return Err(error);
    }
    Ok(json!({
        "action": if previous.is_some() { "stopped" } else { "unchanged" },
        "running": false,
        "service_removed": remove_service,
        "service_id": spec.service_id,
        "endpoint": spec.endpoint,
    }))
}

pub(crate) fn status_mcp_daemon(options: &McpDaemonOptions) -> Result<serde_json::Value, String> {
    let spec = McpDaemonSpec::from_options(options)?;
    let service = PlatformService::for_spec(&spec)?;
    let state_present = spec.state_path().exists();
    let (state, read_error) = match read_daemon_state(&spec.state_path()) {
        Ok(state) => (Some(state), None),
        Err(_error) if !state_present => (None, None),
        Err(error) => (None, Some(error)),
    };
    let (running, health_error) = match state.as_ref() {
        Some(state) => match probe_health(state) {
            Ok(_) => (true, None),
            Err(error) => (false, Some(error)),
        },
        None => (false, None),
    };
    let mut service_status = service.inspect();
    if running && service_status.loaded != Some(false) {
        service_status.state = "running".to_string();
    } else if !running
        && service_status.loaded == Some(true)
        && service_status.state == "unknown"
        && read_daemon_failure(&spec.failure_path()).is_ok()
    {
        service_status.state = "failed".to_string();
    }
    let latest_failure = read_daemon_failure(&spec.failure_path()).ok();
    let recovered = latest_failure.as_ref().map(|failure| {
        state
            .as_ref()
            .and_then(|state| state.started_at_unix_ms)
            .map(|started| running && started >= failure.recorded_at_unix_ms)
    });
    let runtime_version = state
        .as_ref()
        .filter(|_| running)
        .map(|state| state.version.clone());
    let version_mismatch = state
        .as_ref()
        .map(|state| state.version != env!("CARGO_PKG_VERSION"));
    let recommended_action = if !running
        || version_mismatch == Some(true)
        || !service_status.manifest_current
        || service_status.loaded == Some(false)
    {
        Some(json!({
            "code": "start_daemon",
            "command": [
                spec.executable.to_string_lossy(),
                "mcp",
                "daemon",
                "start",
                "--config",
                spec.config_path.to_string_lossy(),
                "--port",
                spec.port.to_string(),
            ],
        }))
    } else {
        None
    };
    Ok(json!({
        "running": running,
        "pid": state.as_ref().map(|state| state.pid),
        "endpoint": state.as_ref().map(|state| state.endpoint.clone()).unwrap_or_else(|| spec.endpoint.clone()),
        "service_id": spec.service_id,
        "repository_fingerprint": spec.repository_fingerprint,
        "state_path": spec.state_path(),
        "managed_service_installed": service.manifest_path().exists(),
        "service_manifest": service.manifest_path(),
        "controller_version": env!("CARGO_PKG_VERSION"),
        "runtime_version": runtime_version,
        "version_mismatch": version_mismatch,
        "daemon_state": {
            "present": state_present,
            "healthy": running,
            "pid": state.as_ref().map(|state| state.pid),
            "version": state.as_ref().map(|state| state.version.clone()),
            "started_at_unix_ms": state.as_ref().and_then(|state| state.started_at_unix_ms),
            "read_error": read_error,
            "health_error": health_error,
        },
        "service": service_status,
        "latest_failure": latest_failure,
        "recovered": recovered.flatten(),
        "recommended_action": recommended_action,
    }))
}
mod startup;
pub(crate) use startup::*;
mod provision;
use provision::*;
mod response;
use response::*;
mod wait;
use wait::*;
mod verify;
use verify::*;
mod rollback;
pub(super) use rollback::*;
mod reconcile;
pub(super) use reconcile::*;
