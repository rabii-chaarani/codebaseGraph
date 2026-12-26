use super::*;
pub(super) fn rename(
    existing: &str,
    source_name: &str,
    destination_name: &str,
) -> Result<RenamedNativeConfig, String> {
    let source = find_toml_block(existing, source_name)
        .ok_or_else(|| format!("MCP server {source_name} was not found"))?;
    let source_url = parse_toml_http_url(&source)
        .ok_or_else(|| format!("MCP server {source_name} is not an HTTP entry"))?;
    if let Some(destination) = find_toml_block(existing, destination_name) {
        if parse_toml_http_url(&destination).as_deref() != Some(source_url.as_str()) {
            return Err(move_http::conflict(source_name, destination_name));
        }
        return Ok(move_http::result(
            remove_toml_block(existing, source_name).0,
            "deduplicated",
        ));
    }
    let renamed = source.replace(
        &format!("[mcp_servers.{source_name}]"),
        &format!("[mcp_servers.{destination_name}]"),
    );
    let without_source = remove_toml_block(existing, source_name).0;
    let text = upsert_toml_block(&without_source, destination_name, &renamed).0;
    Ok(move_http::result(text, "renamed"))
}
