use super::*;
pub(super) fn names(
    target: &ResolvedMcpTarget,
    source_name: &str,
    destination_name: &str,
) -> Result<(), String> {
    if target.locality == McpTargetLocality::Manual {
        return Err("manual MCP registrations cannot be renamed automatically".to_string());
    }
    if source_name.trim().is_empty() || destination_name.trim().is_empty() {
        return Err("MCP server names must not be empty".to_string());
    }
    if source_name == destination_name {
        return Err("source and destination MCP server names must differ".to_string());
    }
    Ok(())
}
