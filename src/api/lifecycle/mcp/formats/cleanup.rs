use super::*;
pub(super) fn apply(
    adapter: &str,
    descriptor: &McpServerDescriptor,
    legacy_server_names: &[String],
    mut rendered: RenderedNativeConfig,
) -> Result<RenderedNativeConfig, String> {
    rendered.legacy_cleanup = apply_legacy_cleanup(
        adapter,
        rendered.text.as_str(),
        descriptor.name.as_str(),
        legacy_server_names,
    )?;
    if let Some(cleaned_text) = rendered
        .legacy_cleanup
        .get("text")
        .and_then(serde_json::Value::as_str)
    {
        rendered.text = cleaned_text.to_string();
    }
    if rendered.action == "unchanged"
        && rendered
            .legacy_cleanup
            .get("action")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|value| value != "unchanged")
    {
        rendered.action = "updated".to_string();
    }
    Ok(rendered)
}
