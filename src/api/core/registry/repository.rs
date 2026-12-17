use super::*;
pub(super) const OPERATIONS: [OperationDescriptor; 5] = [
    OperationDescriptor {
        id: "setup",
        summary: "Install graph state and optional MCP configuration",
        request_schema: empty_request_schema,
        surfaces: &["api", "cli"],
        supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
        mcp_tool_name: None,
    },
    OperationDescriptor {
        id: "reinstall",
        summary: "Rebuild graph state after backup/restore choreography",
        request_schema: empty_request_schema,
        surfaces: &["api", "cli"],
        supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
        mcp_tool_name: None,
    },
    OperationDescriptor {
        id: "uninstall",
        summary: "Remove graph state and related MCP configuration",
        request_schema: empty_request_schema,
        surfaces: &["api", "cli"],
        supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
        mcp_tool_name: None,
    },
    OperationDescriptor {
        id: "mcp-install",
        summary: "Register the graph tool with a supported client",
        request_schema: empty_request_schema,
        surfaces: &["api", "cli"],
        supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
        mcp_tool_name: None,
    },
    OperationDescriptor {
        id: "refresh",
        summary: "Refresh changed paths via incremental materialization",
        request_schema: empty_request_schema,
        surfaces: &["api", "cli"],
        supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
        mcp_tool_name: None,
    },
];
