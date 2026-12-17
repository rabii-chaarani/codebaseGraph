use super::*;
pub(super) fn validate(
    descriptor: &McpServerDescriptor,
    present: bool,
    matches: bool,
    policy: McpExistingEntryPolicy,
) -> Result<(), String> {
    if present && !matches && policy == McpExistingEntryPolicy::RejectDifferent {
        return Err(format!(
            "refusing to overwrite existing MCP server {} with a different command or args",
            descriptor.name
        ));
    }
    Ok(())
}
pub(super) fn action(
    existing: Option<&str>,
    text: &str,
    previous: Option<&str>,
    patch: &str,
) -> &'static str {
    if existing == Some(text) {
        "unchanged"
    } else if previous.is_none() {
        "created"
    } else if previous == Some(patch.trim_end()) {
        "unchanged"
    } else {
        "updated"
    }
}
