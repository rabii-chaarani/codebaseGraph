use super::*;
pub(in crate::api::lifecycle::mcp::formats) fn rename_codex_registration(
    existing: &str,
    source_name: &str,
    destination_name: &str,
) -> Result<RenamedNativeConfig, String> {
    let Some(source_block) = find_toml_block(existing, source_name) else {
        return Ok(RenamedNativeConfig {
            text: existing.to_string(),
            action: "unchanged".to_string(),
            registration: None,
        });
    };
    let registration = parse_toml_stdio_entry(&source_block)?;
    let (text, action) = replace(
        existing,
        source_name,
        destination_name,
        &source_block,
        &registration,
    )?;
    Ok(RenamedNativeConfig {
        text,
        action: action.into(),
        registration: Some(registration),
    })
}
fn replace(
    existing: &str,
    source_name: &str,
    destination_name: &str,
    source_block: &str,
    registration: &ManagedStdioEntry,
) -> Result<(String, &'static str), String> {
    if let Some(destination_block) = find_toml_block(existing, destination_name) {
        if parse_toml_stdio_entry(&destination_block)? != *registration {
            return Err(format!(
                "refusing to rename MCP server {source_name}: destination {destination_name} has a different command or args"
            ));
        }
        return Ok((remove_toml_block(existing, source_name).0, "deduplicated"));
    }
    let renamed_block = headers(source_block, source_name, destination_name);
    let without_source = remove_toml_block(existing, source_name).0;
    let (text, _) = upsert_toml_block(&without_source, destination_name, &renamed_block);
    Ok((text, "renamed"))
}
pub(super) fn headers(source_block: &str, source_name: &str, destination_name: &str) -> String {
    source_block
        .replace(
            &format!("[mcp_servers.{source_name}]"),
            &format!("[mcp_servers.{destination_name}]"),
        )
        .replace(
            &format!("[mcp_servers.{source_name}.env]"),
            &format!("[mcp_servers.{destination_name}.env]"),
        )
}
