use super::*;
pub(in crate::api::lifecycle::mcp::formats) fn rename_json_registration(
    adapter: &str,
    existing: &str,
    source_name: &str,
    destination_name: &str,
) -> Result<RenamedNativeConfig, String> {
    let mut payload = object::load(Some(existing))?;
    let root_path = json_adapter_root_path(adapter);
    let container = json_container_mut(&mut payload, &root_path)?;
    let Some(source) = container.get(source_name).cloned() else {
        return Ok(unchanged(existing));
    };
    let registration = parse_json_stdio_entry(&source)?;
    let action = destination::move_entry(
        container,
        source_name,
        destination_name,
        source,
        &registration,
    )?;
    container.remove(source_name);
    Ok(RenamedNativeConfig {
        text: serde_json::to_string_pretty(&payload).map_err(|error| error.to_string())? + "\n",
        action: action.to_string(),
        registration: Some(registration),
    })
}
fn unchanged(existing: &str) -> RenamedNativeConfig {
    RenamedNativeConfig {
        text: existing.to_string(),
        action: "unchanged".to_string(),
        registration: None,
    }
}
