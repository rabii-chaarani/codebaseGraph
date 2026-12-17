use super::*;
pub(super) fn validate(
    previous: Option<&serde_json::Value>,
    descriptor: &McpServerDescriptor,
) -> Result<(), String> {
    if let Some(previous) = previous {
        let recognized_stdio = parse_json_stdio_entry(previous)
            .ok()
            .is_some_and(|candidate| candidate == descriptor_signature(descriptor));
        if !recognized_stdio {
            return Err(format!(
                "refusing to overwrite existing MCP server {} because it is not the recognized managed stdio entry",
                descriptor.name
            ));
        }
    }
    Ok(())
}
