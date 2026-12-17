use super::*;
pub(super) fn respond(
    method: &str,
    request_id: serde_json::Value,
    message: &serde_json::Value,
    session: &mut McpSession,
    options: &McpServeOptions,
    execution_context: ExecutionContext,
) -> serde_json::Value {
    let result = match method {
        "initialize" => Ok(initialize(message, session)),
        "ping" => Ok(json!({})),
        "tools/list" => generate_mcp_specs(),
        "tools/call" => call(message, options, execution_context),
        _ => {
            return rpc_error(
                request_id,
                -32601,
                &format!("Unsupported MCP method: {method}"),
            );
        }
    };
    match result {
        Ok(result) => json!({"jsonrpc": "2.0", "id": request_id, "result": result}),
        Err(error) => rpc_error(request_id, -32602, &error),
    }
}
fn initialize(message: &serde_json::Value, session: &mut McpSession) -> serde_json::Value {
    let requested = message
        .get("params")
        .and_then(|params| params.get("protocolVersion"))
        .and_then(serde_json::Value::as_str)
        .unwrap_or("");
    let protocol_version = negotiate_protocol_version(requested);
    session.protocol_version = Some(protocol_version.to_string());
    json!({
        "protocolVersion": protocol_version,
        "capabilities": {"tools": {"listChanged": false}},
        "serverInfo": {"name": "codebase_graph", "version": env!("CARGO_PKG_VERSION")},
    })
}
fn call(
    message: &serde_json::Value,
    options: &McpServeOptions,
    execution_context: ExecutionContext,
) -> Result<serde_json::Value, String> {
    let params = message.get("params").cloned().unwrap_or_else(|| json!({}));
    let tool_name = params
        .get("name")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("");
    let arguments = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    super::super::tools::mcp_call_tool_result_with_context(
        tool_name,
        &arguments,
        options,
        execution_context,
    )
}
