use super::state::McpDaemonState;
use super::{CONTROL_HEADER, DAEMON_HEALTH_PATH, DAEMON_SHUTDOWN_PATH};
use crate::mcp_client::call_mcp_tool;
use serde_json::json;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub(crate) fn probe_daemon_endpoint(endpoint: &str) -> Result<serde_json::Value, String> {
    let port = endpoint_port(endpoint).ok_or_else(|| "invalid daemon endpoint URL".to_string())?;
    http_json_request(port, "GET", DAEMON_HEALTH_PATH, &[], None)
}

pub(crate) fn verify_daemon_endpoint(
    endpoint: &str,
    expected_fingerprint: Option<&str>,
) -> Result<serde_json::Value, String> {
    verify_daemon_endpoint_with_root(endpoint, expected_fingerprint, None)
}

pub(super) fn verify_daemon_endpoint_with_root(
    endpoint: &str,
    expected_fingerprint: Option<&str>,
    expected_repo_root: Option<&Path>,
) -> Result<serde_json::Value, String> {
    let health = probe_daemon_endpoint(endpoint)?;
    if health.get("server").and_then(serde_json::Value::as_str) != Some("codebase-graph") {
        return Err("HTTP endpoint did not identify itself as codebase-graph".to_string());
    }
    if let Some(expected) = expected_fingerprint {
        if health
            .get("repository_fingerprint")
            .and_then(serde_json::Value::as_str)
            != Some(expected)
        {
            return Err(
                "HTTP endpoint repository fingerprint does not match setup config".to_string(),
            );
        }
    }
    let port = endpoint_port(endpoint).ok_or_else(|| "invalid daemon endpoint URL".to_string())?;
    let initialized = http_json_response(
        port,
        "POST",
        "/mcp",
        &[],
        Some(&json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {"protocolVersion": crate::api::CodebaseGraphApi::latest_mcp_protocol_version()}
        })),
    )?;
    let session_id = initialized
        .headers
        .get("mcp-session-id")
        .ok_or_else(|| "HTTP initialize response did not return an MCP session ID".to_string())?;
    let tools = http_json_response(
        port,
        "POST",
        "/mcp",
        &[
            ("mcp-session-id", session_id.as_str()),
            (
                "mcp-protocol-version",
                crate::api::CodebaseGraphApi::latest_mcp_protocol_version(),
            ),
        ],
        Some(&json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/list",
            "params": {}
        })),
    )?;
    let listed = tools
        .payload
        .pointer("/result/tools")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| "HTTP tools/list response did not contain tool schemas".to_string())?;
    let has_health = listed.iter().any(|tool| {
        tool.get("name").and_then(serde_json::Value::as_str) == Some("graph_health")
            && tool.get("inputSchema").is_some()
    });
    let has_search = listed.iter().any(|tool| {
        tool.get("name").and_then(serde_json::Value::as_str) == Some("graph_search")
            && tool.get("inputSchema").is_some()
    });
    if !has_health || !has_search {
        return Err("HTTP endpoint is missing required graph tool schemas".to_string());
    }
    let graph_health_result = call_mcp_tool(
        endpoint,
        expected_fingerprint,
        expected_repo_root,
        "graph_health",
        json!({
            "include_structured_content": true,
            "output_format": "json",
        }),
        Duration::from_secs(15),
    )?;
    if graph_health_result
        .pointer("/structuredContent/graph_readable")
        .and_then(serde_json::Value::as_bool)
        != Some(true)
    {
        return Err("HTTP graph_health reported an unreadable graph".to_string());
    }
    let graph_health = json!({
        "status": 200,
        "payload": {"result": graph_health_result},
    });
    let mut repository_root_verified = expected_repo_root.is_none();
    if let Some(expected_root) = expected_repo_root {
        let actual_root = graph_health
            .get("payload")
            .unwrap_or(&serde_json::Value::Null)
            .pointer("/result/structuredContent/repo_root")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| {
                "HTTP graph_health response did not contain structured repository root".to_string()
            })?;
        let actual_root = PathBuf::from(actual_root).canonicalize().map_err(|error| {
            format!("HTTP graph_health repository root is not readable: {error}")
        })?;
        let expected_root = expected_root
            .canonicalize()
            .map_err(|error| format!("expected daemon repository root is not readable: {error}"))?;
        if actual_root != expected_root {
            return Err(format!(
                "HTTP graph_health repository root {} does not match expected {}",
                actual_root.display(),
                expected_root.display()
            ));
        }
        repository_root_verified = true;
    }
    Ok(json!({
        "ok": true,
        "health": health,
        "initialize": initialized.payload,
        "graph_health": graph_health["payload"].clone(),
        "tool_count": listed.len(),
        "checks": {
            "server_identity": true,
            "repository_fingerprint": expected_fingerprint.is_none_or(|expected| health["repository_fingerprint"] == expected),
            "initialize": true,
            "tool_schemas": true,
            "repository_root": repository_root_verified,
        }
    }))
}

pub(super) fn probe_health(state: &McpDaemonState) -> Result<serde_json::Value, String> {
    let health = probe_daemon_endpoint(&state.endpoint)?;
    if health.get("server").and_then(serde_json::Value::as_str) != Some("codebase-graph")
        || health.get("pid").and_then(serde_json::Value::as_u64) != Some(u64::from(state.pid))
        || health
            .get("repository_fingerprint")
            .and_then(serde_json::Value::as_str)
            != Some(state.repository_fingerprint.as_str())
        || health.get("service_id").and_then(serde_json::Value::as_str)
            != Some(state.service_id.as_str())
    {
        return Err("daemon health identity does not match persisted state".to_string());
    }
    Ok(health)
}

pub(super) fn request_shutdown(state: &McpDaemonState) -> Result<(), String> {
    let port =
        endpoint_port(&state.endpoint).ok_or_else(|| "invalid daemon endpoint URL".to_string())?;
    http_json_request(
        port,
        "POST",
        DAEMON_SHUTDOWN_PATH,
        &[(CONTROL_HEADER, state.control_token.as_str())],
        Some(&json!({})),
    )?;
    Ok(())
}

fn http_json_request(
    port: u16,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: Option<&serde_json::Value>,
) -> Result<serde_json::Value, String> {
    Ok(http_json_response(port, method, path, headers, body)?.payload)
}

struct HttpClientResponse {
    payload: serde_json::Value,
    headers: std::collections::BTreeMap<String, String>,
}

fn http_json_response(
    port: u16,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: Option<&serde_json::Value>,
) -> Result<HttpClientResponse, String> {
    http_json_response_with_timeout(port, method, path, headers, body, Duration::from_secs(2))
}

fn http_json_response_with_timeout(
    port: u16,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: Option<&serde_json::Value>,
    timeout: Duration,
) -> Result<HttpClientResponse, String> {
    let mut stream = TcpStream::connect(("127.0.0.1", port))
        .map_err(|error| format!("failed to connect to managed MCP daemon: {error}"))?;
    stream
        .set_read_timeout(Some(timeout))
        .map_err(|error| error.to_string())?;
    let body = body
        .map(serde_json::to_vec)
        .transpose()
        .map_err(|error| error.to_string())?
        .unwrap_or_default();
    write!(
        stream,
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n",
        body.len()
    )
    .map_err(|error| error.to_string())?;
    for (name, value) in headers {
        write!(stream, "{name}: {value}\r\n").map_err(|error| error.to_string())?;
    }
    write!(stream, "\r\n").map_err(|error| error.to_string())?;
    stream.write_all(&body).map_err(|error| error.to_string())?;
    let mut response = Vec::new();
    stream
        .read_to_end(&mut response)
        .map_err(|error| format!("failed to read managed MCP daemon response: {error}"))?;
    let split = response
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .ok_or_else(|| "managed MCP daemon returned an invalid HTTP response".to_string())?;
    let head = String::from_utf8_lossy(&response[..split]);
    let status = head
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(500);
    let payload = serde_json::from_slice::<serde_json::Value>(&response[split + 4..])
        .unwrap_or_else(|_| json!({}));
    if status / 100 != 2 {
        return Err(format!(
            "managed MCP daemon returned HTTP {status}: {payload}"
        ));
    }
    let headers = head
        .lines()
        .skip(1)
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.trim().to_ascii_lowercase(), value.trim().to_string()))
        .collect();
    Ok(HttpClientResponse { payload, headers })
}

pub(super) fn endpoint_port(endpoint: &str) -> Option<u16> {
    let authority = endpoint.strip_prefix("http://127.0.0.1:")?;
    authority.split('/').next()?.parse::<u16>().ok()
}
