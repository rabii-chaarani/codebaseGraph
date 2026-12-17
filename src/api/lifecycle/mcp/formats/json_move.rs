use super::*;
pub(super) fn rename(
    adapter: &str,
    existing: &str,
    source_name: &str,
    destination_name: &str,
) -> Result<RenamedNativeConfig, String> {
    let mut payload = serde_json::from_str::<serde_json::Value>(existing)
        .map_err(|error| format!("MCP config must contain a JSON object: {error}"))?;
    let container = json_container_mut(&mut payload, &json_adapter_root_path(adapter))?;
    let source = container
        .get(source_name)
        .cloned()
        .ok_or_else(|| format!("MCP server {source_name} was not found"))?;
    let action = if let Some(destination) = container.get(destination_name) {
        if destination != &source {
            return Err(move_http::conflict(source_name, destination_name));
        }
        "deduplicated"
    } else {
        container.insert(destination_name.to_string(), source);
        "renamed"
    };
    container.remove(source_name);
    let text = serde_json::to_string_pretty(&payload).map_err(|error| error.to_string())? + "\n";
    Ok(move_http::result(text, action))
}
