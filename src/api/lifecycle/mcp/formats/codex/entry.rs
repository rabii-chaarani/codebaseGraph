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
    let mut command = None;
    let mut args = None;
    for line in block.lines() {
        let trimmed = line.trim();
        if let Some(value) = trimmed.strip_prefix("command = ") {
            command = Some(
                serde_json::from_str::<String>(value)
                    .map_err(|_| "existing MCP TOML command is not parseable".to_string())?,
            );
        } else if let Some(value) = trimmed.strip_prefix("args = ") {
            args = Some(
                serde_json::from_str::<Vec<String>>(value)
                    .map_err(|_| "existing MCP TOML args are not parseable".to_string())?,
            );
        }
    }
    Ok(ManagedStdioEntry {
        command: command.ok_or_else(|| "existing MCP TOML block is missing command".to_string())?,
        args: args.ok_or_else(|| "existing MCP TOML block is missing args".to_string())?,
    })
}
