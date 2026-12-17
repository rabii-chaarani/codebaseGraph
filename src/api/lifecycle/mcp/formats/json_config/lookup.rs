pub(in crate::api::lifecycle::mcp::formats) fn json_container<'a>(
    payload: &'a serde_json::Value,
    path: &[&str],
) -> Result<Option<&'a serde_json::Map<String, serde_json::Value>>, String> {
    let Some(mut cursor) = payload.as_object() else {
        return Err("MCP config must contain a JSON object".to_string());
    };
    for key in path {
        let Some(next) = cursor.get(*key) else {
            return Ok(None);
        };
        cursor = next
            .as_object()
            .ok_or_else(|| format!("MCP config key must contain an object: {}", path.join(".")))?;
    }
    Ok(Some(cursor))
}
