use super::*;
pub(in crate::api::lifecycle::mcp::formats) fn render_hermes_http_config(
    existing: Option<&str>,
    descriptor: &McpServerDescriptor,
    url: &str,
) -> Result<RenderedNativeConfig, String> {
    let existing_text = existing.unwrap_or_default();
    let (mut entries, previous) = parse_hermes_endpoint_entries(existing_text)?;
    let endpoint = ManagedHermesEndpoint::Http {
        url: url.to_string(),
    };
    if entries.get(&descriptor.name) == Some(&endpoint) {
        return Ok(result::unchanged(
            existing_text,
            json!({"url":url}),
            previous,
        ));
    }
    validate(entries.get(&descriptor.name), descriptor)?;
    let existed = entries.contains_key(&descriptor.name);
    entries.insert(descriptor.name.clone(), endpoint);
    let patch = hermes_yaml_block_from_endpoint_entries(&entries);
    let (text, _) = upsert_marked_block(existing_text, &patch);
    Ok(result::changed(
        text,
        if existed { "updated" } else { "created" },
        json!({"url":url}),
        patch,
    ))
}
fn validate(
    previous: Option<&ManagedHermesEndpoint>,
    descriptor: &McpServerDescriptor,
) -> Result<(), String> {
    if let Some(previous) = previous {
        let recognized = matches!(
            previous,
            ManagedHermesEndpoint::Stdio(entry) if entry == &descriptor_signature(descriptor)
        );
        if !recognized {
            return Err(format!(
                "refusing to overwrite existing MCP server {} because it is not the recognized managed stdio entry",
                descriptor.name
            ));
        }
    }
    Ok(())
}
