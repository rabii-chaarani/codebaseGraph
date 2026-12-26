use super::*;
pub(super) fn json_stdio_matches(
    previous: &serde_json::Value,
    descriptor: &McpServerDescriptor,
) -> Result<bool, String> {
    Ok(parse_json_stdio_entry(previous)? == descriptor_signature(descriptor))
}

pub(in crate::api::lifecycle::mcp::formats) fn parse_json_stdio_entry(
    value: &serde_json::Value,
) -> Result<ManagedStdioEntry, String> {
    let object = value
        .as_object()
        .ok_or_else(|| "existing MCP entry must be an object".to_string())?;
    let command = object
        .get("command")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| "existing MCP entry must define a string command".to_string())?;
    let args = object
        .get("args")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| "existing MCP entry must define a string args array".to_string())?
        .iter()
        .map(|value| {
            value
                .as_str()
                .map(str::to_string)
                .ok_or_else(|| "existing MCP entry args must be strings".to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(ManagedStdioEntry {
        command: command.to_string(),
        args,
    })
}
