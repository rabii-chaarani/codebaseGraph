use super::*;
pub(in crate::api::lifecycle::mcp::formats) fn render_json_http_config(
    adapter: &str,
    existing: Option<&str>,
    descriptor: &McpServerDescriptor,
    url: &str,
    headers: &BTreeMap<String, String>,
) -> Result<RenderedNativeConfig, String> {
    let mut payload = object::load(existing)?;
    let entry = http_json_entry(adapter, url, headers);
    let root_path = json_adapter_root_path(adapter);
    let previous = json_container_mut(&mut payload, &root_path)?
        .get(&descriptor.name)
        .cloned();
    if previous.as_ref() == Some(&entry) {
        return Ok(unchanged(existing, entry, payload));
    }
    validate(previous.as_ref(), descriptor)?;
    json_container_mut(&mut payload, &root_path)?.insert(descriptor.name.clone(), entry.clone());
    changed(payload, entry, &root_path, descriptor, previous.is_some())
}
fn changed(
    payload: serde_json::Value,
    entry: serde_json::Value,
    root_path: &[&str],
    descriptor: &McpServerDescriptor,
    existed: bool,
) -> Result<RenderedNativeConfig, String> {
    let text = serde_json::to_string_pretty(&payload).map_err(|error| error.to_string())? + "\n";
    Ok(RenderedNativeConfig {
        action: if !existed { "created" } else { "updated" }.to_string(),
        text,
        entry: entry.clone(),
        patch: json!({"path": root_path, "server_name": descriptor.name, "entry": entry}),
        payload,
        legacy_cleanup: json!({"action": "unchanged", "requested": []}),
    })
}
