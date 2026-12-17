pub(in crate::adapters::mcp::daemon) fn required_tool_count(
    tools: &serde_json::Value,
) -> Result<usize, String> {
    let listed = tools
        .pointer("/result/tools")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| "HTTP tools/list response did not contain tool schemas".to_string())?;
    let has_health = listed.iter().any(|tool| {
        tool.get("name").and_then(serde_json::Value::as_str) == Some("graph_health")
            && tool.get("inputSchema").is_some()
    });
    let has_search = listed.iter().any(|tool| {
        tool.get("name").and_then(serde_json::Value::as_str) == Some("graph_search")
            && tool.get("inputSchema").is_some()
    });
    if !has_health || !has_search {
        return Err("HTTP endpoint is missing required graph tool schemas".to_string());
    }
    Ok(listed.len())
}
