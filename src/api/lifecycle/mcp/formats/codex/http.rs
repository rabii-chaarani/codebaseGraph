use super::*;
pub(in crate::api::lifecycle::mcp::formats) fn render_codex_http_config(
    existing: Option<&str>,
    descriptor: &McpServerDescriptor,
    url: &str,
    headers: &BTreeMap<String, String>,
) -> Result<RenderedNativeConfig, String> {
    let patch = patch(descriptor, url, headers)?;
    let entry =
        json!({"url": url, "http_headers": headers, "startup_timeout_sec": descriptor.timeout});
    let existing_text = existing.unwrap_or_default();
    let previous = find_toml_block(existing_text, &descriptor.name);
    if let Some(block) = previous.as_ref() {
        if parse_toml_http_url(block).as_deref() == Some(url) {
            return Ok(result::unchanged(existing_text, entry, block));
        }
        validate(block, descriptor)?;
    }
    let (text, previous) = upsert_toml_block(existing_text, &descriptor.name, &patch);
    let action = if previous.is_none() {
        "created"
    } else {
        "updated"
    };
    Ok(result::changed(text, action.into(), entry, patch))
}
fn validate(block: &str, descriptor: &McpServerDescriptor) -> Result<(), String> {
    let recognized_stdio = parse_toml_stdio_entry(block)
        .ok()
        .is_some_and(|entry| entry == descriptor_signature(descriptor));
    if !recognized_stdio {
        return Err(format!(
                "refusing to overwrite existing MCP server {} because it is not the recognized managed stdio entry",
                descriptor.name
            ));
    }
    Ok(())
}
