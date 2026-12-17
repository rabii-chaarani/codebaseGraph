use super::lifecycle::reconciliation_reasons;
#[cfg(unix)]
use super::service::commands::service_not_loaded;
use super::service::render::{render_launchd, render_systemd, render_task_scheduler};
use super::service::status::{parse_launchd_status, parse_systemd_status, PlatformServiceStatus};
use super::state::{
    read_daemon_failure, write_daemon_failure, McpDaemonState, MAX_FAILURE_MESSAGE_BYTES,
};
use super::{repository_fingerprint, service_id, stable_daemon_port, McpDaemonSpec};
use serde_json::json;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_spec() -> McpDaemonSpec {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let repo_root = env::temp_dir().join(format!(
        "codebase-graph-daemon-unit-{}-{unique}",
        std::process::id()
    ));
    let state_dir = repo_root.join(".codebaseGraph");
    fs::create_dir_all(&state_dir).unwrap();
    McpDaemonSpec {
        config_path: state_dir.join("config.json"),
        repo_root,
        state_dir,
        port: 43123,
        endpoint: "http://127.0.0.1:43123/mcp".to_string(),
        repository_fingerprint: "0123456789abcdef0123456789abcdef".to_string(),
        service_id: "io.codebasegraph.mcp.0123456789abcdef".to_string(),
        executable: PathBuf::from("/Applications/Codebase Graph/codebase-graph"),
    }
}

fn matching_state(spec: &McpDaemonSpec) -> McpDaemonState {
    McpDaemonState {
        pid: 42,
        version: env!("CARGO_PKG_VERSION").to_string(),
        started_at_unix_ms: Some(100),
        endpoint: spec.endpoint.clone(),
        repository_fingerprint: spec.repository_fingerprint.clone(),
        service_id: spec.service_id.clone(),
        control_token: "do-not-log-this-token".to_string(),
    }
}

fn spec() -> McpDaemonSpec {
    McpDaemonSpec {
        config_path: PathBuf::from("/tmp/repo with spaces/.codebaseGraph/config.json"),
        repo_root: PathBuf::from("/tmp/repo with spaces"),
        state_dir: PathBuf::from("/tmp/repo with spaces/.codebaseGraph"),
        port: 43123,
        endpoint: "http://127.0.0.1:43123/mcp".to_string(),
        repository_fingerprint: "0123456789abcdef0123456789abcdef".to_string(),
        service_id: "io.codebasegraph.mcp.0123456789abcdef".to_string(),
        executable: PathBuf::from("/Applications/Codebase Graph/codebase-graph"),
    }
}

#[test]
fn stable_ports_and_service_ids_are_repository_scoped() {
    let left = Path::new("/tmp/repository-a");
    let right = Path::new("/tmp/repository-b");
    assert_eq!(stable_daemon_port(left), stable_daemon_port(left));
    assert_ne!(repository_fingerprint(left), repository_fingerprint(right));
    assert_ne!(
        service_id(&repository_fingerprint(left)),
        service_id(&repository_fingerprint(right))
    );
}

#[test]
fn service_manifests_quote_paths_and_request_single_instance_restart() {
    let spec = spec();
    let launchd = render_launchd(&spec);
    assert!(launchd.contains("<key>KeepAlive</key><true/>"));
    assert!(launchd.contains("<key>ThrottleInterval</key><integer>10</integer>"));
    assert!(launchd.contains("<key>mcp-http</key>"));
    assert!(launchd.contains("<key>SockServiceName</key><integer>43123</integer>"));
    assert!(launchd.contains("repo with spaces"));
    let systemd = render_systemd(&spec);
    assert!(systemd.contains("Restart=always"));
    assert!(systemd.contains("RestartSec=10"));
    assert!(systemd.contains("\"/Applications/Codebase Graph/codebase-graph\""));
    let task = render_task_scheduler(&spec);
    assert!(task.contains("<MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>"));
    assert!(task.contains("<RestartOnFailure>"));
    assert!(task.contains("<Interval>PT1M</Interval><Count>255</Count>"));
}

#[test]
fn failure_snapshot_is_bounded_private_and_replaced_atomically() {
    let spec = temp_spec();
    let message = format!("{}é", "x".repeat(MAX_FAILURE_MESSAGE_BYTES));
    let first = write_daemon_failure(&spec, "listener_bind", &message).unwrap();
    assert!(first.message.len() <= MAX_FAILURE_MESSAGE_BYTES);
    assert!(std::str::from_utf8(first.message.as_bytes()).is_ok());
    assert!(!first.message.contains("do-not-log-this-token"));

    let second = write_daemon_failure(&spec, "accept_loop", "replacement").unwrap();
    assert_eq!(read_daemon_failure(&spec.failure_path()).unwrap(), second);
    assert_eq!(second.phase, "accept_loop");
    assert_eq!(second.message, "replacement");

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(spec.failure_path())
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
    }
    fs::remove_dir_all(&spec.repo_root).unwrap();
}

#[test]
fn older_daemon_state_without_start_timestamp_remains_readable() {
    let spec = spec();
    let state: McpDaemonState = serde_json::from_value(json!({
        "pid": 7,
        "version": "1.4.2",
        "endpoint": spec.endpoint,
        "repository_fingerprint": spec.repository_fingerprint,
        "service_id": spec.service_id,
        "control_token": "legacy",
    }))
    .unwrap();
    assert_eq!(state.started_at_unix_ms, None);
}

#[test]
fn launchd_status_parser_reports_running_and_failed_jobs() {
    let mut running = PlatformServiceStatus::new("launchd", true, true);
    running.loaded = Some(true);
    parse_launchd_status(
        "state = running\npid = 123\nlast exit code = 1\nstate = active\n",
        &mut running,
    );
    assert_eq!(running.state, "running");
    assert_eq!(running.manager_state.as_deref(), Some("running"));
    assert_eq!(running.pid, Some(123));
    assert_eq!(running.last_exit_code, Some(1));

    let mut failed = PlatformServiceStatus::new("launchd", true, true);
    failed.loaded = Some(true);
    parse_launchd_status("state = not running\nlast exit code = 1\n", &mut failed);
    assert_eq!(failed.state, "failed");
    assert_eq!(failed.pid, None);

    let mut killed = PlatformServiceStatus::new("launchd", true, true);
    killed.loaded = Some(true);
    parse_launchd_status(
        "state = not running\nlast terminating signal = Killed: 9\n",
        &mut killed,
    );
    assert_eq!(killed.state, "failed");
    assert_eq!(killed.result.as_deref(), Some("Killed: 9"));

    let mut stopped = PlatformServiceStatus::new("launchd", true, true);
    stopped.loaded = Some(true);
    parse_launchd_status("state = not running\nlast exit code = 0\n", &mut stopped);
    assert_eq!(stopped.state, "stopped");
}

#[test]
fn systemd_status_parser_reports_running_failed_and_missing_fields() {
    let mut running = PlatformServiceStatus::new("systemd", true, true);
    parse_systemd_status(
        "LoadState=loaded\nActiveState=active\nSubState=running\nMainPID=81\nExecMainStatus=0\nResult=success\n",
        &mut running,
    );
    assert_eq!(running.loaded, Some(true));
    assert_eq!(running.state, "running");
    assert_eq!(running.manager_state.as_deref(), Some("active/running"));
    assert_eq!(running.pid, Some(81));

    let mut failed = PlatformServiceStatus::new("systemd", true, true);
    parse_systemd_status(
        "LoadState=loaded\nActiveState=failed\nSubState=failed\nMainPID=0\nExecMainStatus=1\nResult=exit-code\n",
        &mut failed,
    );
    assert_eq!(failed.state, "failed");
    assert_eq!(failed.last_exit_code, Some(1));
    assert_eq!(failed.result.as_deref(), Some("exit-code"));

    let mut unknown = PlatformServiceStatus::new("systemd", true, true);
    parse_systemd_status("unexpected output", &mut unknown);
    assert_eq!(unknown.loaded, None);
    assert_eq!(unknown.state, "unknown");
}

#[test]
fn reconciliation_is_idempotent_and_fails_closed_on_identity_mismatch() {
    let spec = spec();
    let state = matching_state(&spec);
    let mut service = PlatformServiceStatus::new("launchd", true, true);
    service.loaded = Some(true);
    assert!(reconciliation_reasons(&spec, Some(&state), true, &service)
        .unwrap()
        .is_empty());

    let mut stale = state.clone();
    stale.version = "0.0.0".to_string();
    stale.endpoint = "http://127.0.0.1:49999/mcp".to_string();
    service.loaded = Some(false);
    service.manifest_current = false;
    assert_eq!(
        reconciliation_reasons(&spec, Some(&stale), false, &service).unwrap(),
        vec![
            "endpoint_mismatch",
            "manifest_drift",
            "runtime_version_mismatch",
            "service_not_loaded",
        ]
    );

    let mut foreign = state;
    foreign.repository_fingerprint = "foreign".to_string();
    assert!(reconciliation_reasons(&spec, Some(&foreign), true, &service).is_err());
}

#[cfg(unix)]
#[test]
fn manager_missing_messages_are_recognized_without_localized_status_parsing() {
    fn output(stderr: &str) -> std::process::Output {
        use std::os::unix::process::ExitStatusExt;
        std::process::Output {
            status: std::process::ExitStatus::from_raw(1 << 8),
            stdout: Vec::new(),
            stderr: stderr.as_bytes().to_vec(),
        }
    }

    assert!(service_not_loaded(&output("Could not find service")));
    assert!(service_not_loaded(&output(
        "Unit example.service could not be found"
    )));
    assert!(service_not_loaded(&output(
        "The system cannot find the file specified"
    )));
}

#[test]
fn service_identity_is_stable_through_neutral_boundary() {
    let fingerprint = "1234567890abcdef00";
    let id = super::identity::service_id(fingerprint);
    assert_eq!(id, "io.codebasegraph.mcp.1234567890abcdef");
    assert_eq!(id, crate::daemon_service::service_id(fingerprint));
}
#[test]
fn daemon_port_accepts_only_nonzero_u16() {
    assert!(super::config::parse_port("0").is_err());
    assert!(super::config::parse_port("65536").is_err());
    assert_eq!(super::config::parse_port("65535").unwrap(), 65535);
}
#[test]
fn daemon_message_limit_stops_at_utf8_boundary() {
    assert_eq!(super::state::truncate_utf8("aé", 2), "a");
    assert_eq!(super::state::truncate_utf8("aé", 3), "aé");
}
#[test]
fn rollback_retains_both_failures() {
    assert_eq!(
        super::lifecycle::rollback_message("start".into(), Some("stop".into())),
        "start; additionally failed to roll back the service: stop"
    );
}
#[test]
fn recovery_requires_running_since_last_failure() {
    use super::lifecycle::status::recovered;
    assert_eq!(recovered(true, Some(3), Some(3)), Some(true));
    assert_eq!(recovered(false, Some(4), Some(3)), Some(false));
    assert_eq!(recovered(true, None, Some(3)), None);
}
#[test]
fn probe_requires_both_tool_schemas() {
    let data = serde_json::json!({"result":{"tools":[{"name":"graph_health","inputSchema":{}}]}});
    assert!(super::probe::schemas::required_tool_count(&data).is_err());
}
#[test]
fn shutdown_needs_post_and_the_control_token() {
    use super::serve::authorized;
    assert!(authorized("POST", Some("abc"), "abc"));
    assert!(!authorized("GET", Some("abc"), "abc"));
    assert!(!authorized("POST", None, "abc"));
    assert!(!authorized("POST", Some("other"), "abc"));
}
#[test]
fn missing_unit_wins_over_active_state() {
    assert_eq!(
        super::service::status::systemd_state(Some("not-found"), Some("active"), None),
        "not_loaded"
    );
}
#[test]
fn platform_programs_are_explicit() {
    use super::service::PlatformService;
    let service = PlatformService::Systemd {
        spec: spec(),
        path: "unit".into(),
    };
    assert_eq!(service.program(), "systemctl");
}
