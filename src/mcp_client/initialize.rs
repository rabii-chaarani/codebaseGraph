use super::*;
impl McpLoopbackSession {
    pub(crate) fn connect(
        endpoint: &str,
        expected_fingerprint: Option<&str>,
        timeout: Duration,
    ) -> Result<Self, String> {
        let deadline = Instant::now() + timeout;
        verify_health_identity(endpoint, expected_fingerprint, timeout)?;
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err("managed MCP initialize exceeded its deadline".to_string());
        }

        let session_id = initialize(endpoint, remaining)?;
        Ok(Self {
            endpoint: endpoint.to_string(),
            session_id,
        })
    }
}
fn initialize(endpoint: &str, remaining: Duration) -> Result<String, String> {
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
        .ok_or_else(|| "managed MCP initialize response did not return a session ID".to_string())?
        .clone();
    Ok(session_id)
}
