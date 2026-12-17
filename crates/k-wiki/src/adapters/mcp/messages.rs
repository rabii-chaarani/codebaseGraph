use super::*;
pub fn handle_message<F, G>(
    message: Value,
    session: &mut McpSession,
    schema_provider: &mut F,
    dispatch: &mut G,
) -> Option<Value>
where
    F: FnMut(&'static str) -> Value,
    G: FnMut(&str, &Value) -> Result<TransportPayload, TransportError>,
{
    let request_id = message.get("id").cloned().unwrap_or(Value::Null);
    let method = message["method"].as_str().unwrap_or_default();

    if method.starts_with("notifications/") {
        if method == "notifications/initialized" {
            session.initialized = true;
        }
        return None;
    }
    if matches!(method, "tools/list" | "tools/call") && session.protocol_version.is_none() {
        return Some(rpc_error(
            request_id,
            -32002,
            "MCP session is not initialized",
        ));
    }
    let result = dispatch_method(method, &message, session, schema_provider, dispatch);
    response::encode(request_id, result)
}
fn dispatch_method<F, G>(
    method: &str,
    message: &Value,
    session: &mut McpSession,
    schema_provider: &mut F,
    dispatch: &mut G,
) -> Result<Value, TransportError>
where
    F: FnMut(&'static str) -> Value,
    G: FnMut(&str, &Value) -> Result<TransportPayload, TransportError>,
{
    match method {
        "initialize" => Ok(protocol::initialize(message, session)),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(generate_tool_specs(schema_provider)),
        "tools/call" => {
            let (tool_name, arguments) = call::parameters(message);
            call::call_tool(tool_name, &arguments, dispatch)
        }
        _ => Err(TransportError::new(
            "unsupported_method",
            format!("Unsupported MCP method: {method}"),
        )),
    }
}
