use super::*;
pub(in crate::api::lifecycle::mcp::formats) fn render_codex_config(
    existing: Option<&str>,
    descriptor: &McpServerDescriptor,
    existing_entry_policy: McpExistingEntryPolicy,
) -> Result<RenderedNativeConfig, String> {
    let entry = descriptor.stdio_entry(false, true);
    let patch = codex_toml_block(descriptor);
    if let Some(previous) = find_toml_block(existing.unwrap_or_default(), &descriptor.name) {
        if policy::matches(&previous, descriptor, existing_entry_policy)? {
            return Ok(result::unchanged(
                existing.unwrap_or_default(),
                entry,
                &previous,
            ));
        }
    }
    let (text, previous) =
        upsert_toml_block(existing.unwrap_or_default(), &descriptor.name, &patch);
    let action = policy::action(existing, &text, previous.as_deref(), &patch);
    Ok(result::changed(text, action, entry, patch))
}
