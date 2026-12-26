use super::*;
pub(in crate::api::lifecycle::mcp::formats) fn render_json_config(
    adapter: &str,
    existing: Option<&str>,
    descriptor: &McpServerDescriptor,
    existing_entry_policy: McpExistingEntryPolicy,
) -> Result<RenderedNativeConfig, String> {
    let mut payload = object::load(existing)?;
    let root_path = json_adapter_root_path(adapter);
    let include_type = !matches!(adapter, "claude" | "generic");
    let entry = descriptor.stdio_entry(include_type, false);
    let previous = json_container_mut(&mut payload, &root_path)?
        .get(&descriptor.name)
        .cloned();
    let matching_managed_entry =
        policy::matches(previous.as_ref(), descriptor, existing_entry_policy)?;
    if !matching_managed_entry {
        json_container_mut(&mut payload, &root_path)?
            .insert(descriptor.name.clone(), entry.clone());
    }
    let action = if matching_managed_entry {
        "unchanged".to_string()
    } else {
        policy::action_for_json(previous.as_ref(), &entry, existing.is_some())
    };
    finish(existing, payload, entry, action)
}
fn finish(
    existing: Option<&str>,
    payload: serde_json::Value,
    entry: serde_json::Value,
    action: String,
) -> Result<RenderedNativeConfig, String> {
    let text = serde_json::to_string_pretty(&payload).map_err(|error| error.to_string())? + "\n";
    let action = if existing == Some(text.as_str()) {
        "unchanged".to_string()
    } else {
        action
    };
    Ok(RenderedNativeConfig {
        text,
        action,
        entry,
        patch: payload.clone(),
        payload,
        legacy_cleanup: json!({"action": "unchanged", "requested": []}),
    })
}
