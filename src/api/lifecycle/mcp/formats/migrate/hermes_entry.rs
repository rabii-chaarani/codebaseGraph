use super::*;
pub(super) fn hermes_entry(
    text: &str,
    d: &McpServerDescriptor,
    url: &str,
) -> Result<Option<String>, String> {
    let (mut entries, block) = parse_hermes_endpoint_entries(text)?;
    let Some(entry) = entries.get(&d.name) else {
        return Ok(None);
    };
    let desired = ManagedHermesEndpoint::Stdio(model::descriptor_signature(d));
    if *entry == desired {
        return Ok(None);
    }
    let expected = ManagedHermesEndpoint::Http {
        url: url.to_owned(),
    };
    let current = hermes_yaml_block_from_endpoint_entries(&entries);
    if *entry != expected || block.as_deref() != Some(current.trim_end()) {
        return Err(format!("Unrecognized Hermes entry for {}", d.name));
    }
    entries.insert(d.name.clone(), desired);
    Ok(Some(
        upsert_marked_block(text, &hermes_yaml_block_from_endpoint_entries(&entries)).0,
    ))
}
