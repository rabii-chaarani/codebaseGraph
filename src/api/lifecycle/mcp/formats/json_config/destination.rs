use super::*;
pub(super) fn move_entry(
    container: &mut serde_json::Map<String, serde_json::Value>,
    source_name: &str,
    destination_name: &str,
    source: serde_json::Value,
    registration: &ManagedStdioEntry,
) -> Result<&'static str, String> {
    let action = if let Some(destination) = container.get(destination_name) {
        let destination = parse_json_stdio_entry(destination)?;
        if destination != *registration {
            return Err(format!(
                "refusing to rename MCP server {source_name}: destination {destination_name} has a different command or args"
            ));
        }
        "deduplicated"
    } else {
        container.insert(destination_name.to_string(), source);
        "renamed"
    };
    Ok(action)
}
