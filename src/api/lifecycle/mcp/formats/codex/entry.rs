use super::*;
pub(super) fn toml_stdio_matches(
    block: &str,
    descriptor: &McpServerDescriptor,
) -> Result<bool, String> {
    Ok(parse_toml_stdio_entry(block)? == descriptor_signature(descriptor))
}

pub(in crate::api::lifecycle) fn parse_toml_stdio_entry(
    block: &str,
) -> Result<ManagedStdioEntry, String> {
    let parsed: Registration = basic_toml::from_str(block)
        .map_err(|_| "existing MCP TOML block is not parseable".to_string())?;
    let mut entries = parsed.mcp_servers.into_values();
    let entry = entries.next().ok_or("missing MCP server")?;
    if entries.next().is_some() {
        return Err("ambiguous MCP TOML block".into());
    }
    Ok(ManagedStdioEntry {
        command: entry
            .command
            .ok_or("existing MCP TOML block is missing command")?,
        args: entry
            .args
            .ok_or("existing MCP TOML block is missing args")?,
    })
}

#[derive(serde::Deserialize)]
struct Registration {
    mcp_servers: std::collections::BTreeMap<String, Entry>,
}

#[derive(serde::Deserialize)]
struct Entry {
    command: Option<String>,
    args: Option<Vec<String>>,
}
