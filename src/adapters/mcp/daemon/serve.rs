use super::config::{McpDaemonOptions, McpDaemonSpec};
use super::process::become_process_group_owner;
use super::state::{
    now_unix_ms, open_private_file, record_daemon_failure_message, remove_state_if_owned,
    rotating_control_token, write_private_state, McpDaemonState,
};
use super::{CONTROL_HEADER, DAEMON_HEALTH_PATH, DAEMON_SHUTDOWN_PATH, DAEMON_TRANSPORT_VERSION};
use crate::adapters::mcp::dispatcher::{
    serve_http_dispatcher, ControlResponse, DispatcherSnapshot,
};
use crate::adapters::mcp::http::HttpResponse;
use crate::adapters::mcp::options::{McpHttpOptions, McpServeOptions};
use crate::adapters::mcp::refresh::start_configured_api;
use fs2::FileExt;
use serde_json::json;
use std::fs;
use std::net::TcpListener;

pub(crate) fn serve_mcp_daemon(options: &McpDaemonOptions) -> Result<(), String> {
    let spec = McpDaemonSpec::from_options(options)?;
    fs::create_dir_all(&spec.state_dir).map_err(|error| {
        format!(
            "failed to create daemon state directory {}: {error}",
            spec.state_dir.display()
        )
    })?;
    become_process_group_owner()
        .map_err(|error| record_daemon_failure_message(&spec, "process_group", error))?;
    let lock = open_private_file(&spec.lock_path())
        .map_err(|error| record_daemon_failure_message(&spec, "lock_open", error))?;
    lock.try_lock_exclusive().map_err(|error| {
        record_daemon_failure_message(
            &spec,
            "lock_acquire",
            format!(
                "MCP daemon is already running for repository {}: {error}",
                spec.repo_root.display()
            ),
        )
    })?;
    let listener = bind_daemon_listener(&spec).map_err(|error| {
        record_daemon_failure_message(
            &spec,
            "listener_bind",
            format!("failed to bind or activate managed MCP daemon: {error}"),
        )
    })?;
    let serve = McpServeOptions::parse(
        &[
            "--repo-root".to_string(),
            spec.repo_root.to_string_lossy().to_string(),
            "--config".to_string(),
            spec.config_path.to_string_lossy().to_string(),
        ],
        "",
    )
    .map_err(|error| record_daemon_failure_message(&spec, "api_options", error))?;
    let mut http = McpHttpOptions {
        serve,
        host: "127.0.0.1".to_string(),
        port: spec.port,
        endpoint_path: "/mcp".to_string(),
        allow_remote: false,
        auth_token: None,
    };
    http.serve.api = Some(
        start_configured_api(&http.serve)
            .map_err(|error| record_daemon_failure_message(&spec, "api_initialization", error))?,
    );
    let state = McpDaemonState {
        pid: std::process::id(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        started_at_unix_ms: Some(now_unix_ms()),
        endpoint: spec.endpoint.clone(),
        repository_fingerprint: spec.repository_fingerprint.clone(),
        service_id: spec.service_id.clone(),
        control_token: rotating_control_token(&spec),
    };
    write_private_state(&spec.state_path(), &state)
        .map_err(|error| record_daemon_failure_message(&spec, "state_publish", error))?;
    let result = daemon_accept_loop(&http, listener, &state);
    remove_state_if_owned(&spec.state_path(), state.pid);
    let _ = FileExt::unlock(&lock);
    result.map_err(|error| record_daemon_failure_message(&spec, "accept_loop", error))
}

fn bind_daemon_listener(spec: &McpDaemonSpec) -> Result<TcpListener, String> {
    #[cfg(target_os = "macos")]
    if let Some(listener) = activate_launchd_listener()? {
        return Ok(listener);
    }
    TcpListener::bind(("127.0.0.1", spec.port)).map_err(|error| error.to_string())
}

#[cfg(target_os = "macos")]
fn activate_launchd_listener() -> Result<Option<TcpListener>, String> {
    use std::ffi::CString;
    use std::os::fd::FromRawFd;

    extern "C" {
        fn launch_activate_socket(
            name: *const libc::c_char,
            fds: *mut *mut libc::c_int,
            count: *mut libc::size_t,
        ) -> libc::c_int;
    }

    let name = CString::new("mcp-http").expect("launchd socket name is static");
    let mut fds = std::ptr::null_mut();
    let mut count = 0_usize;
    let result = unsafe { launch_activate_socket(name.as_ptr(), &mut fds, &mut count) };
    if result == libc::ENOENT || result == libc::ESRCH {
        return Ok(None);
    }
    if result != 0 {
        return Err(format!(
            "launchd socket activation failed: {}",
            std::io::Error::from_raw_os_error(result)
        ));
    }
    if count != 1 || fds.is_null() {
        if !fds.is_null() {
            for index in 0..count {
                unsafe { libc::close(*fds.add(index)) };
            }
            unsafe { libc::free(fds.cast()) };
        }
        return Err(format!(
            "launchd returned {count} descriptors for the managed MCP socket; expected one"
        ));
    }
    let fd = unsafe { *fds };
    unsafe { libc::free(fds.cast()) };
    Ok(Some(unsafe { TcpListener::from_raw_fd(fd) }))
}

fn daemon_accept_loop(
    options: &McpHttpOptions,
    listener: TcpListener,
    daemon: &McpDaemonState,
) -> Result<(), String> {
    let result = serve_http_dispatcher(
        listener,
        options,
        None,
        |request, stats: DispatcherSnapshot| {
            if request.path == DAEMON_HEALTH_PATH {
                let status = if request.method == "GET" { 200 } else { 405 };
                return Some(ControlResponse {
                    response: HttpResponse::json(
                        status,
                        json!({
                            "ok": true,
                            "server": "codebase-graph",
                            "pid": daemon.pid,
                            "version": daemon.version,
                            "endpoint": daemon.endpoint,
                            "repository_fingerprint": daemon.repository_fingerprint,
                            "service_id": daemon.service_id,
                            "transport_version": DAEMON_TRANSPORT_VERSION,
                            "transport": {
                                "admitted_connections": stats.admitted_connections,
                                "active_operation": stats.active_operation,
                                "overload_rejections": stats.overload_rejections,
                                "deadline_expirations": stats.deadline_expirations,
                                "queued_operations": 0,
                            },
                        }),
                    ),
                    shutdown_after_response: false,
                });
            }
            if request.path == DAEMON_SHUTDOWN_PATH {
                let authorized = request.method == "POST"
                    && request.header(CONTROL_HEADER) == Some(daemon.control_token.as_str());
                return Some(ControlResponse {
                    response: if authorized {
                        HttpResponse::json(200, json!({"ok": true, "pid": daemon.pid}))
                    } else {
                        HttpResponse::json(401, json!({"ok": false, "error": "unauthorized"}))
                    },
                    shutdown_after_response: authorized,
                });
            }
            None
        },
    );
    if let Some(api) = options.serve.api.as_ref() {
        api.drain_owned_operation();
    }
    result
}
