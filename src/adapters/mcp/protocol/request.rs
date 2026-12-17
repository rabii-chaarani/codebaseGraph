use super::*;
pub(in crate::adapters) fn handle_mcp_message_with_context(
    message: serde_json::Value,
    session: &mut McpSession,
    options: &McpServeOptions,
    execution_context: ExecutionContext,
) -> Option<serde_json::Value> {
    let request_id = message["id"].clone();
    let method = message["method"].as_str().unwrap_or_default();
    if notification(method, session) {
        return None;
    }
    if matches!(method, "tools/list" | "tools/call") && session.protocol_version.is_none() {
        return Some(rpc_error(
            request_id,
            -32002,
            "MCP session is not initialized",
        ));
    }
    Some(super::dispatch::respond(
        method,
        request_id,
        &message,
        session,
        options,
        execution_context,
    ))
}
fn notification(method: &str, session: &mut McpSession) -> bool {
    if method == "notifications/initialized" {
        session.initialized = true;
    }
    method.starts_with("notifications/")
}
