use super::config::{McpDaemonOptions, McpDaemonSpec};
use super::probe::{probe_health, request_shutdown, verify_daemon_endpoint_with_root};
use super::process::{force_stop_process_group, pid_is_alive};
use super::service::status::PlatformServiceStatus;
use super::service::PlatformService;
use super::state::{
    acquire_bounded_lock, append_latest_failure, now_unix_ms, read_daemon_failure,
    read_daemon_state, record_service_failure_if_newer, remove_stale_daemon_state,
    remove_state_if_owned, validate_daemon_identity, McpDaemonState,
};
use super::{START_TIMEOUT, STOP_TIMEOUT};
use serde_json::json;
use std::fs;
use std::thread;
use std::time::{Duration, Instant};

const DAEMON_SERVICE_LOCK_FILE: &str = "mcp-daemon-service.lock";

pub(crate) fn start_mcp_daemon(options: &McpDaemonOptions) -> Result<serde_json::Value, String> {
    let spec = McpDaemonSpec::from_options(options)?;
    fs::create_dir_all(&spec.state_dir).map_err(|error| {
        format!(
            "failed to create daemon state directory {}: {error}",
            spec.state_dir.display()
        )
    })?;
    let _provision_lock = acquire_bounded_lock(
        &spec.state_dir.join(DAEMON_SERVICE_LOCK_FILE),
        START_TIMEOUT,
    )?;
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
            verify_daemon_endpoint_with_root(
                &state.endpoint,
                Some(&spec.repository_fingerprint),
                Some(&spec.repo_root),
            )?;
            return Ok(json!({
                "action": "unchanged",
                "running": true,
                "pid": state.pid,
                "endpoint": state.endpoint,
                "service_id": state.service_id,
                "repository_fingerprint": state.repository_fingerprint,
                "runtime_version": state.version,
                "reasons": [],
            }));
        }
        stop_mcp_daemon_inner(&spec, false)?;
    }
    if let Err(start_error) = service.install_and_start() {
        record_service_failure_if_newer(&spec, attempt_started_at, "service_install", &start_error);
        let cleanup_error = service.stop(true).err();
        let _ = fs::remove_file(service.manifest_path());
        return Err(match cleanup_error {
            Some(cleanup_error) => format!(
                "{start_error}; additionally failed to roll back the service: {cleanup_error}"
            ),
            None => start_error,
        });
    }
    let deadline = Instant::now() + START_TIMEOUT;
    let mut verification_error = None;
    while Instant::now() < deadline {
        if let Ok(state) = read_daemon_state(&spec.state_path()) {
            if probe_health(&state).is_ok() {
                let state_matches = validate_daemon_identity(&spec, &state).and_then(|_| {
                    if state.endpoint != spec.endpoint {
                        Err(
                            "managed MCP daemon endpoint does not match requested endpoint"
                                .to_string(),
                        )
                    } else if state.version != env!("CARGO_PKG_VERSION") {
                        Err(
                            "managed MCP daemon version does not match controller version"
                                .to_string(),
                        )
                    } else {
                        Ok(())
                    }
                });
                match state_matches.and_then(|_| {
                    verify_daemon_endpoint_with_root(
                        &state.endpoint,
                        Some(&spec.repository_fingerprint),
                        Some(&spec.repo_root),
                    )
                    .map(|_| ())
                }) {
                    Ok(_) => {
                        return Ok(json!({
                            "action": if healthy.is_some() { "restarted" } else { "started" },
                            "running": true,
                            "pid": state.pid,
                            "endpoint": state.endpoint,
                            "service_id": state.service_id,
                            "repository_fingerprint": state.repository_fingerprint,
                            "runtime_version": state.version,
                            "reasons": reasons,
                            "service_manifest": service.manifest_path(),
                        }));
                    }
                    Err(error) => verification_error = Some(error),
                }
            }
        }
        thread::sleep(Duration::from_millis(100));
    }
    let message = format!(
        "managed MCP daemon {} did not become healthy within {} seconds",
        spec.service_id,
        START_TIMEOUT.as_secs()
    );
    let message = match verification_error {
        Some(error) => format!("{message}: last MCP verification error: {error}"),
        None => message,
    };
    record_service_failure_if_newer(
        &spec,
        attempt_started_at,
        "service_health_timeout",
        &message,
    );
    let message = append_latest_failure(&spec, message, attempt_started_at);
    let cleanup_error = service.stop(true).err();
    let _ = fs::remove_file(service.manifest_path());
    Err(match cleanup_error {
        Some(error) => format!("{message}; additionally failed to roll back the service: {error}"),
        None => message,
    })
}

pub(super) fn reconciliation_reasons(
    spec: &McpDaemonSpec,
    state: Option<&McpDaemonState>,
    healthy: bool,
    service: &PlatformServiceStatus,
) -> Result<Vec<&'static str>, String> {
    if let Some(state) = state {
        validate_daemon_identity(spec, state)?;
    }
    let mut reasons = Vec::new();
    if let Some(state) = state {
        if state.endpoint != spec.endpoint {
            reasons.push("endpoint_mismatch");
        }
        if state.version != env!("CARGO_PKG_VERSION") {
            reasons.push("runtime_version_mismatch");
        }
    }
    if !service.manifest_current {
        reasons.push("manifest_drift");
    }
    if service.loaded == Some(false) {
        reasons.push("service_not_loaded");
    }
    if !healthy && reasons.is_empty() {
        reasons.push("not_running");
    }
    reasons.sort_unstable();
    reasons.dedup();
    Ok(reasons)
}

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
