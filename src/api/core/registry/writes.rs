use super::*;
pub(super) const OPERATIONS: [OperationDescriptor; 2] = [
    OperationDescriptor {
        id: "materialize",
        summary: "Scan and build full graph materialization",
        request_schema: empty_request_schema,
        surfaces: &["api", "cli"],
        supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
        mcp_tool_name: None,
    },
    OperationDescriptor {
        id: "plan",
        summary: "Plan materialization without database write",
        request_schema: empty_request_schema,
        surfaces: &["api", "cli"],
        supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
        mcp_tool_name: None,
    },
];
