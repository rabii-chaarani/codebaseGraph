use super::*;
use crate::adapters::mcp::dispatcher::{
    serve_http_dispatcher, ControlResponse, DispatcherSnapshot,
};
use crate::adapters::mcp::http::HttpResponse;
use crate::adapters::mcp::options::McpHttpOptions;
use serde_json::json;
pub(super) fn daemon_accept_loop(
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
                return Some(health(&request.method, daemon, stats));
            }
            if request.path == DAEMON_SHUTDOWN_PATH {
                let allowed = authorized(
                    &request.method,
                    request.header(CONTROL_HEADER),
                    &daemon.control_token,
                );
                return Some(shutdown(allowed, daemon.pid));
            }
            None
        },
    );
    if let Some(api) = options.serve.api.as_ref() {
        api.drain_owned_operation();
    }
    result
}

pub(super) fn shutdown(authorized: bool, pid: u32) -> ControlResponse {
    ControlResponse {
        response: if authorized {
            HttpResponse::json(200, json!({"ok": true, "pid": pid}))
        } else {
            HttpResponse::json(401, json!({"ok": false, "error": "unauthorized"}))
        },
        shutdown_after_response: authorized,
    }
}
pub(super) fn health(
    method: &str,
    daemon: &McpDaemonState,
    stats: DispatcherSnapshot,
) -> ControlResponse {
    let status = if method == "GET" { 200 } else { 405 };
    ControlResponse {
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
    }
}
