use super::*;
pub(super) fn url(
    adapter: &str,
    existing: &str,
    server_name: &str,
) -> Result<Option<String>, String> {
    let payload = read(existing)?;
    Ok(json_container(&payload, &json_adapter_root_path(adapter))?
        .and_then(|container| container.get(server_name))
        .and_then(|entry| entry.get("url"))
        .and_then(serde_json::Value::as_str)
        .map(str::to_string))
}
pub(super) fn read(existing: &str) -> Result<serde_json::Value, String> {
    if existing.trim().is_empty() {
        return Ok(json!({}));
    }
    serde_json::from_str(existing)
        .map_err(|error| format!("MCP config must contain a JSON object: {error}"))
}
