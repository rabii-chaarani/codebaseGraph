use super::*;
use api::{mcp_operation_descriptors, AccessMode};
pub fn tools() -> Vec<ToolDefinition> {
    mcp_operation_descriptors()
        .into_iter()
        .map(definition)
        .collect()
}
pub(super) fn definition(descriptor: &api::OperationDescriptor) -> ToolDefinition {
    ToolDefinition {
        identifier: descriptor
            .mcp_tool_name
            .expect("MCP descriptor must have a tool name"),
        display_name: descriptor
            .mcp_display_name
            .expect("MCP descriptor must have a display name"),
        access: match descriptor.access {
            AccessMode::Read => ToolAccess::Read,
            AccessMode::Write => ToolAccess::Write,
        },
        description: descriptor.summary,
    }
}
pub fn generate_tool_specs<F>(mut schema_provider: F) -> Value
where
    F: FnMut(&'static str) -> Value,
{
    let tools = tools();
    json!({
        "tools": tools.iter().map(|tool| {
            json!({
                "name": tool.identifier,
                "title": tool.display_name,
                "description": tool.description,
                "inputSchema": schema_provider(tool.identifier),
                "annotations": {
                    "readOnlyHint": matches!(tool.access, ToolAccess::Read),
                    "wikiAccess": match tool.access {
                        ToolAccess::Read => "read",
                        ToolAccess::Write => "write",
                    },
                }
            })
        }).collect::<Vec<_>>()
    })
}

pub(super) fn lookup(tool_name: &str) -> Result<&'static api::OperationDescriptor, TransportError> {
    api::mcp_operation_descriptor(tool_name).ok_or_else(|| {
        TransportError::new(
            "unknown_tool",
            format!("Unknown Knowledge Wiki MCP tool: {tool_name}"),
        )
    })
}
