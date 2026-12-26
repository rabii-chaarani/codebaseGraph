use super::*;
pub(in crate::api::lifecycle::mcp::formats) fn render_hermes_config(
    existing: Option<&str>,
    descriptor: &McpServerDescriptor,
    existing_entry_policy: McpExistingEntryPolicy,
) -> Result<RenderedNativeConfig, String> {
    let entry = descriptor.stdio_entry(true, false);
    let original = existing.unwrap_or_default();
    let (mut managed, previous) = parse_hermes_managed_entries(original)?;
    let previous_entry = managed.get(&descriptor.name);
    let matching_managed_entry = previous_entry == Some(&descriptor_signature(descriptor));
    policy::validate(
        descriptor,
        previous_entry.is_some(),
        matching_managed_entry,
        existing_entry_policy,
    )?;
    let already_uses_multi_server_block = previous
        .as_deref()
        .is_some_and(|block| block.contains("# codebaseGraph MCP servers start"));
    if matching_managed_entry && already_uses_multi_server_block {
        return Ok(result::unchanged(original, entry, previous));
    }
    managed.insert(descriptor.name.clone(), descriptor_signature(descriptor));
    let patch = hermes_yaml_block_from_entries(&managed);
    let (text, _) = upsert_marked_block(original, &patch);
    let action = policy::action(existing, &text, previous.as_deref(), &patch);
    Ok(result::changed(text, action, entry, patch))
}
