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
const EXPECTED: [&str; 11] = [
    "graph_calls",
    "graph_context",
    "graph_health",
    "graph_impact",
    "graph_query",
    "graph_query_helpers",
    "graph_references",
    "graph_resolve",
    "graph_schema",
    "graph_search",
    "graph_syntax",
];
fn tools(message: &Value, result: &Object) -> Result<(), String> {
    let mut names = result
        .get("tools")
        .and_then(Value::as_array)
        .and_then(|tools| {
            tools
                .iter()
                .map(|tool| tool["name"].as_str())
                .collect::<Option<Vec<_>>>()
        })
        .ok_or_else(|| format!("invalid MCP tools/list response: {message}"))?;
    names.sort_unstable();
    if names != EXPECTED {
        return Err(format!(
            "expected the MCP tool catalog {EXPECTED:?}, got {names:?}"
        ));
    }
    Ok(())
}
