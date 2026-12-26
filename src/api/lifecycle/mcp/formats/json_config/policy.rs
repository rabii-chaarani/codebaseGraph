use super::*;
pub(super) fn matches(
    previous: Option<&serde_json::Value>,
    descriptor: &McpServerDescriptor,
    policy: McpExistingEntryPolicy,
) -> Result<bool, String> {
    let Some(value) = previous else {
        return Ok(false);
    };
    let matched = json_stdio_matches(value, descriptor);
    if policy == McpExistingEntryPolicy::RejectDifferent {
        return match matched? {
            true => Ok(true),
            false => Err(format!(
                "refusing to overwrite existing MCP server {} with a different command or args",
                descriptor.name
            )),
        };
    }
    Ok(matched.unwrap_or(false))
}
pub(super) fn action_for_json(
    previous: Option<&serde_json::Value>,
    next_value: &serde_json::Value,
    file_exists: bool,
) -> String {
    if !file_exists {
        "created".to_string()
    } else if previous == Some(next_value) {
        "unchanged".to_string()
    } else {
        "updated".to_string()
    }
}
