//! Small, bounded HTTP/MCP client used by local integrations.
//!
//! This module deliberately only accepts the repository daemon's IPv4 loopback
//! endpoint.  It does not start a process, open a graph database, or refresh a
//! repository; callers are expected to use the managed daemon selected by the
//! install config.

use crate::api::{HOOK_TIMEOUT_HEADER, MAX_HOOK_TIMEOUT};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream};
use std::path::Path;
use std::time::{Duration, Instant};

const MAX_RESPONSE_BYTES: usize = 2 * 1024 * 1024;

#[derive(Debug, Clone)]
pub(crate) struct McpHttpResponse {
    pub(crate) status: u16,
    pub(crate) payload: Value,
    pub(crate) headers: BTreeMap<String, String>,
}

/// A short-lived Streamable HTTP MCP session. Hook invocations use one
/// session for health and search so a prompt does not pay two handshakes.
pub(crate) struct McpLoopbackSession {
    endpoint: String,
    session_id: String,
}

pub(crate) fn endpoint_port(endpoint: &str) -> Result<u16, String> {
    let authority = endpoint
        .strip_prefix("http://127.0.0.1:")
        .ok_or_else(|| "managed MCP endpoint must use http://127.0.0.1:<port>".to_string())?;
    let (port, path) = authority
        .split_once('/')
        .ok_or_else(|| "managed MCP endpoint must include the /mcp path".to_string())?;
    let port = port
        .parse::<u16>()
        .map_err(|_| "managed MCP endpoint port is invalid".to_string())?;
    if port == 0 || path != "mcp" {
        return Err("managed MCP endpoint must use a non-zero /mcp port".to_string());
    }
    Ok(port)
}

pub(crate) fn loopback_http_json_request(
    endpoint: &str,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: Option<&Value>,
    timeout: Duration,
) -> Result<McpHttpResponse, String> {
    loopback_http_json_request_with_hook_deadline(
        endpoint, method, path, headers, body, timeout, None,
    )
}

mod budget;
mod headers;
mod request;
mod response;
use headers::*;
use request::loopback_http_json_request_with_hook_deadline;
fn remaining_until(deadline: Instant, operation: &str) -> Result<Duration, String> {
    let remaining = deadline.saturating_duration_since(Instant::now());
    if remaining.is_zero() {
        return Err(format!("{operation} exceeded its deadline"));
    }
    Ok(remaining)
}

fn hook_timeout_header_value(
    hook_deadline: Instant,
    io_deadline: Instant,
) -> Result<String, String> {
    let hook_remaining = hook_deadline.saturating_duration_since(Instant::now());
    let io_remaining = io_deadline.saturating_duration_since(Instant::now());
    let remaining = hook_remaining.min(io_remaining).min(MAX_HOOK_TIMEOUT);
    let millis = remaining.as_millis();
    if millis == 0 {
        return Err("managed MCP tool call exceeded its deadline".to_string());
    }
    Ok(millis.to_string())
}

fn format_io_error(operation: &str, error: std::io::Error) -> String {
    if matches!(
        error.kind(),
        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
    ) {
        format!("{operation}: managed MCP request exceeded its deadline")
    } else {
        format!("{operation}: {error}")
    }
}

fn write_all_until(
    stream: &mut TcpStream,
    mut bytes: &[u8],
    deadline: Instant,
    operation: &str,
) -> Result<(), String> {
    while !bytes.is_empty() {
        let remaining = remaining_until(deadline, "managed MCP request")?;
        stream
            .set_write_timeout(Some(remaining))
            .map_err(|error| format_io_error(operation, error))?;
        match stream.write(bytes) {
            Ok(0) => return Err(format!("{operation}: connection closed while writing")),
            Ok(written) => bytes = &bytes[written..],
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(format_io_error(operation, error)),
        }
    }
    Ok(())
}

fn read_http_response(stream: &mut TcpStream, deadline: Instant) -> Result<Vec<u8>, String> {
    let mut response = Vec::new();
    let mut buffer = [0_u8; 8192];
    let split = loop {
        let read_limit = (MAX_RESPONSE_BYTES + 1 - response.len()).min(buffer.len());
        if read_limit == 0 {
            return Err("managed MCP daemon response exceeded the bounded size".to_string());
        }
        let count = read_until(stream, &mut buffer[..read_limit], deadline)?;
        if count == 0 {
            return Err("managed MCP daemon returned an invalid HTTP response".to_string());
        }
        response.extend_from_slice(&buffer[..count]);
        if let Some(split) = response.windows(4).position(|window| window == b"\r\n\r\n") {
            break split;
        }
    };

    let head = String::from_utf8_lossy(&response[..split]);
    let mut content_length = None;
    let mut chunked = false;
    for line in head.lines().skip(1) {
        if let Some((name, value)) = line.split_once(':') {
            if name.trim().eq_ignore_ascii_case("content-length") {
                content_length = value.trim().parse::<usize>().ok();
            } else if name.trim().eq_ignore_ascii_case("transfer-encoding") {
                chunked = value
                    .split(',')
                    .any(|encoding| encoding.trim().eq_ignore_ascii_case("chunked"));
            }
        }
    }
    let body_start = split + 4;
    if let Some(content_length) = content_length.filter(|_| !chunked) {
        let expected_len = body_start
            .checked_add(content_length)
            .filter(|length| *length <= MAX_RESPONSE_BYTES)
            .ok_or_else(|| "managed MCP daemon response exceeded the bounded size".to_string())?;
        if response.len() > expected_len {
            response.truncate(expected_len);
        }
        while response.len() < expected_len {
            let read_limit = (expected_len - response.len()).min(buffer.len());
            let count = read_until(stream, &mut buffer[..read_limit], deadline)?;
            if count == 0 {
                return Err("managed MCP daemon returned an incomplete HTTP response".to_string());
            }
            response.extend_from_slice(&buffer[..count]);
        }
    } else {
        while response.len() <= MAX_RESPONSE_BYTES {
            let read_limit = (MAX_RESPONSE_BYTES + 1 - response.len()).min(buffer.len());
            let count = read_until(stream, &mut buffer[..read_limit], deadline)?;
            if count == 0 {
                break;
            }
            response.extend_from_slice(&buffer[..count]);
        }
        if response.len() > MAX_RESPONSE_BYTES {
            return Err("managed MCP daemon response exceeded the bounded size".to_string());
        }
    }
    Ok(response)
}

fn read_until(
    stream: &mut TcpStream,
    buffer: &mut [u8],
    deadline: Instant,
) -> Result<usize, String> {
    loop {
        let remaining = remaining_until(deadline, "managed MCP response")?;
        stream.set_read_timeout(Some(remaining)).map_err(|error| {
            format_io_error("failed to read managed MCP daemon response", error)
        })?;
        match stream.read(buffer) {
            Ok(count) => return Ok(count),
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error) => {
                return Err(format_io_error(
                    "failed to read managed MCP daemon response",
                    error,
                ));
            }
        }
    }
}

fn verify_health_identity(
    endpoint: &str,
    expected_fingerprint: Option<&str>,
    expected_repo_root: Option<&Path>,
    timeout: Duration,
) -> Result<(), String> {
    let health = loopback_http_json_request(
        endpoint,
        "GET",
        "/_codebasegraph/health",
        &[],
        None,
        timeout,
    )?;
    if health.status / 100 != 2
        || health.payload.get("server").and_then(Value::as_str) != Some("codebase-graph")
    {
        return Err("managed MCP daemon health identity is invalid".to_string());
    }
    if let Some(expected) = expected_fingerprint {
        if health
            .payload
            .get("repository_fingerprint")
            .and_then(Value::as_str)
            != Some(expected)
        {
            return Err(
                "managed MCP daemon repository fingerprint does not match setup config".to_string(),
            );
        }
    }
    // The daemon's transport health response intentionally does not expose the
    // root.  graph_health below carries the structured root and is checked by
    // call_mcp_tool when one is supplied.
    let _ = expected_repo_root;
    Ok(())
}

pub(crate) fn call_mcp_tool(
    endpoint: &str,
    expected_fingerprint: Option<&str>,
    expected_repo_root: Option<&Path>,
    tool_name: &str,
    arguments: Value,
    timeout: Duration,
) -> Result<Value, String> {
    let deadline = Instant::now() + timeout;
    let session = McpLoopbackSession::connect(endpoint, expected_fingerprint, timeout)?;
    let remaining = deadline.saturating_duration_since(Instant::now());
    if remaining.is_zero() {
        return Err("managed MCP tool call exceeded its deadline".to_string());
    }
    session.call_tool(tool_name, arguments, expected_repo_root, remaining)
}

impl McpLoopbackSession {
    pub(crate) fn connect(
        endpoint: &str,
        expected_fingerprint: Option<&str>,
        timeout: Duration,
    ) -> Result<Self, String> {
        let deadline = Instant::now() + timeout;
        verify_health_identity(endpoint, expected_fingerprint, None, timeout)?;
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err("managed MCP initialize exceeded its deadline".to_string());
        }
        let initialized = loopback_http_json_request(
            endpoint,
            "POST",
            "/mcp",
            &[],
            Some(&json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": {"protocolVersion": crate::api::CodebaseGraphApi::latest_mcp_protocol_version()}
            })),
            remaining,
        )?;
        if initialized.status / 100 != 2 {
            return Err(format!(
                "managed MCP initialize returned HTTP {}",
                initialized.status
            ));
        }
        let session_id = initialized
            .headers
            .get("mcp-session-id")
            .ok_or_else(|| {
                "managed MCP initialize response did not return a session ID".to_string()
            })?
            .clone();
        Ok(Self {
            endpoint: endpoint.to_string(),
            session_id,
        })
    }

    pub(crate) fn call_tool(
        &self,
        tool_name: &str,
        arguments: Value,
        expected_repo_root: Option<&Path>,
        timeout: Duration,
    ) -> Result<Value, String> {
        self.call_tool_inner(tool_name, arguments, expected_repo_root, timeout, None)
    }

    pub(crate) fn call_tool_with_deadline(
        &self,
        tool_name: &str,
        arguments: Value,
        expected_repo_root: Option<&Path>,
        timeout: Duration,
        deadline: Instant,
    ) -> Result<Value, String> {
        if !matches!(tool_name, "graph_health" | "graph_search") {
            return Err(
                "hook deadlines are only supported for graph_health and graph_search".to_string(),
            );
        }
        self.call_tool_inner(
            tool_name,
            arguments,
            expected_repo_root,
            timeout,
            Some(deadline),
        )
    }

    fn call_tool_inner(
        &self,
        tool_name: &str,
        arguments: Value,
        expected_repo_root: Option<&Path>,
        timeout: Duration,
        hook_deadline: Option<Instant>,
    ) -> Result<Value, String> {
        let response = loopback_http_json_request_with_hook_deadline(
            &self.endpoint,
            "POST",
            "/mcp",
            &[
                ("mcp-session-id", self.session_id.as_str()),
                (
                    "mcp-protocol-version",
                    crate::api::CodebaseGraphApi::latest_mcp_protocol_version(),
                ),
            ],
            Some(&json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "tools/call",
                "params": {"name": tool_name, "arguments": arguments}
            })),
            timeout,
            hook_deadline,
        )?;
        if response.status / 100 != 2 {
            return Err(format!(
                "managed MCP tool call returned HTTP {}",
                response.status
            ));
        }
        let result = response
            .payload
            .get("result")
            .cloned()
            .unwrap_or(response.payload);
        if result.get("isError").and_then(Value::as_bool) == Some(true) {
            let message = result
                .pointer("/structuredContent/error/message")
                .and_then(Value::as_str)
                .or_else(|| result.pointer("/content/0/text").and_then(Value::as_str))
                .unwrap_or("managed MCP tool returned an error")
                .to_string();
            let retryable = result
                .pointer("/structuredContent/error/retryable")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            return Err(if retryable {
                format!("retryable MCP error: {message}")
            } else {
                message
            });
        }
        if let Some(expected_root) = expected_repo_root {
            if tool_name == "graph_health" {
                let actual = result
                    .pointer("/structuredContent/repo_root")
                    .and_then(Value::as_str)
                    .ok_or_else(|| {
                        "graph_health response did not include repository root".to_string()
                    })?;
                let actual = Path::new(actual).canonicalize().map_err(|error| {
                    format!("graph_health repository root is unreadable: {error}")
                })?;
                let expected = expected_root
                    .canonicalize()
                    .map_err(|error| format!("expected repository root is unreadable: {error}"))?;
                if actual != expected {
                    return Err(format!(
                        "graph_health repository root {} does not match expected {}",
                        actual.display(),
                        expected.display()
                    ));
                }
            }
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests;
