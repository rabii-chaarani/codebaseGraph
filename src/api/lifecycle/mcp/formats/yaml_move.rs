use super::*;
pub(super) fn rename(
    existing: &str,
    source_name: &str,
    destination_name: &str,
) -> Result<RenamedNativeConfig, String> {
    let (mut entries, _) = parse_hermes_endpoint_entries(existing)?;
    let source = entries
        .get(source_name)
        .cloned()
        .ok_or_else(|| format!("MCP server {source_name} was not found"))?;
    let action = if let Some(destination) = entries.get(destination_name) {
        if destination != &source {
            return Err(move_http::conflict(source_name, destination_name));
        }
        "deduplicated"
    } else {
        entries.insert(destination_name.to_string(), source);
        "renamed"
    };
    entries.remove(source_name);
    let patch = hermes_yaml_block_from_endpoint_entries(&entries);
    let text = if entries.is_empty() {
        remove_marked_block(existing).0
    } else {
        upsert_marked_block(existing, &patch).0
    };
    Ok(move_http::result(text, action))
}
