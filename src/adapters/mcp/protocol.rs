use super::options::McpServeOptions;
use super::tools::generate_mcp_specs;
use crate::api::CodebaseGraphApi;
use crate::api::ExecutionContext;
use serde_json::json;

pub(in crate::adapters) fn handle_mcp_message(
    message: serde_json::Value,
    session: &mut McpSession,
    options: &McpServeOptions,
) -> Option<serde_json::Value> {
    handle_mcp_message_with_context(message, session, options, ExecutionContext::default())
}

mod request;
pub(in crate::adapters) use request::handle_mcp_message_with_context;
pub(in crate::adapters) fn parse_mcp_payload(data: &[u8]) -> Result<serde_json::Value, String> {
    let payload: serde_json::Value =
        serde_json::from_slice(data).map_err(|error| error.to_string())?;
    if !payload.is_object() {
        return Err("JSON-RPC payload must be an object".to_string());
    }
    Ok(payload)
}

pub(in crate::adapters) fn negotiate_protocol_version(requested: &str) -> String {
    match requested {
        "2025-11-25" | "2025-06-18" | "2025-03-26" | "2024-11-05" => requested.to_string(),
        _ => CodebaseGraphApi::latest_mcp_protocol_version().to_string(),
    }
}

pub(in crate::adapters) fn rpc_error(
    request_id: serde_json::Value,
    code: i64,
    message: &str,
) -> serde_json::Value {
    json!({
        "jsonrpc": "2.0",
        "id": request_id,
        "error": {
            "code": code,
            "message": message,
        }
    })
}

pub(in crate::adapters) fn is_supported_protocol_version(version: &str) -> bool {
    matches!(
        version,
        "2025-11-25" | "2025-06-18" | "2025-03-26" | "2024-11-05"
    )
}

#[derive(Debug, Default, Clone)]
pub(in crate::adapters) struct McpSession {
    pub(in crate::adapters) protocol_version: Option<String>,
    pub(in crate::adapters) initialized: bool,
}
mod dispatch;
