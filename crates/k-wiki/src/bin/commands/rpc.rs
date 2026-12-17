use super::*;
pub(super) fn respond(
    line: &str,
    session: &mut mcp::McpSession,
    api: &OkfWikiApi<LocalWikiService>,
) -> Option<serde_json::Value> {
    let Ok(message) = serde_json::from_str(line) else {
        return Some(mcp::rpc_error(
            serde_json::Value::Null,
            -32700,
            "Invalid JSON",
        ));
    };
    mcp::handle_message(
        message,
        session,
        &mut |tool_name| {
            mcp_operation_descriptor(tool_name)
                .map(|descriptor| (descriptor.request_schema)())
                .unwrap_or_else(|| serde_json::json!({"type": "object"}))
        },
        &mut |tool_name, arguments| mcp::dispatch_api(api, tool_name, arguments),
    )
}
