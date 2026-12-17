use super::{json, transport::*};
pub(super) fn initialize(port: u16) -> Result<HttpClientResponse, String> {
    http_json_response(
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
    )
}
pub(super) fn tools(
    port: u16,
    initialized: &HttpClientResponse,
) -> Result<serde_json::Value, String> {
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
    Ok(tools.payload)
}
pub(super) fn handshake(port: u16) -> Result<(serde_json::Value, usize), String> {
    let initialized = initialize(port)?;
    let count = super::schemas::required_tool_count(&tools(port, &initialized)?)?;
    Ok((initialized.payload, count))
}
