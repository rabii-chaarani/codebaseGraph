use super::*;
pub(in crate::api::lifecycle::mcp::formats) fn rename_hermes_registration(
    existing: &str,
    source_name: &str,
    destination_name: &str,
) -> Result<RenamedNativeConfig, String> {
    let (mut managed, _) = parse_hermes_managed_entries(existing)?;
    let Some(registration) = managed.get(source_name).cloned() else {
        return Ok(RenamedNativeConfig {
            text: existing.to_string(),
            action: "unchanged".to_string(),
            registration: None,
        });
    };
    let action = resolve(&mut managed, source_name, destination_name, &registration)?;
    managed.remove(source_name);
    let text = if managed.is_empty() {
        remove_marked_block(existing).0
    } else {
        upsert_marked_block(existing, &hermes_yaml_block_from_entries(&managed)).0
    };
    Ok(RenamedNativeConfig {
        text,
        action: action.to_string(),
        registration: Some(registration),
    })
}
fn resolve(
    managed: &mut BTreeMap<String, ManagedStdioEntry>,
    source_name: &str,
    destination_name: &str,
    registration: &ManagedStdioEntry,
) -> Result<&'static str, String> {
    let action = if let Some(destination) = managed.get(destination_name) {
        if destination != registration {
            return Err(format!(
                "refusing to rename MCP server {source_name}: destination {destination_name} has a different command or args"
            ));
        }
        "deduplicated"
    } else {
        managed.insert(destination_name.to_string(), registration.clone());
        "renamed"
    };
    Ok(action)
}
