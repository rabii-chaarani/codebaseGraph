use super::Value;
type Object = serde_json::Map<String, Value>;
pub(super) fn check(id: &Value, message: &Value, result: &Object) -> Result<(), String> {
    match id.as_i64() {
        Some(1) => initialize(message, result),
        Some(2) => tools(message, result),
        _ => Err(format!(
            "MCP stdio smoke received unexpected response id {id}: {message}"
        )),
    }
}
fn initialize(message: &Value, result: &Object) -> Result<(), String> {
    if !result.get("protocolVersion").is_some_and(Value::is_string)
        || !result.get("capabilities").is_some_and(Value::is_object)
        || !result.get("serverInfo").is_some_and(Value::is_object)
    {
        return Err(format!(
                        "MCP initialize response is missing protocolVersion, capabilities, or serverInfo: {message}"
                    ));
    }
    Ok(())
}
fn tools(message: &Value, result: &Object) -> Result<(), String> {
    let has_graph_search = result
        .get("tools")
        .and_then(Value::as_array)
        .is_some_and(|tools| {
            tools.iter().any(|tool| {
                tool.as_object()
                    .and_then(|tool| tool.get("name"))
                    .and_then(Value::as_str)
                    == Some("graph_search")
            })
        });
    if !has_graph_search {
        return Err(format!(
            "MCP tools/list response does not contain a graph_search tool: {message}"
        ));
    }
    Ok(())
}
