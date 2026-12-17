use super::*;
pub(super) fn matches(
    previous: &str,
    descriptor: &McpServerDescriptor,
    policy: McpExistingEntryPolicy,
) -> Result<bool, String> {
    match toml_stdio_matches(previous, descriptor) {
        Ok(true) => Ok(true),
        Ok(false) if policy == McpExistingEntryPolicy::RejectDifferent => Err(format!(
            "refusing to overwrite existing MCP server {} with a different command or args",
            descriptor.name
        )),
        Err(error) if policy == McpExistingEntryPolicy::RejectDifferent => Err(error),
        _ => Ok(false),
    }
}
pub(super) fn action(
    existing: Option<&str>,
    text: &str,
    previous: Option<&str>,
    patch: &str,
) -> String {
    if existing == Some(text) {
        "unchanged".to_string()
    } else if previous.is_none() {
        "created".to_string()
    } else if previous == Some(patch.trim_end()) {
        "unchanged".to_string()
    } else {
        "updated".to_string()
    }
}
