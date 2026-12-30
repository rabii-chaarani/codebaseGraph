use super::*;
pub(super) const OPERATIONS: [OperationDescriptor; 2] = [
    OperationDescriptor {
        id: "materialize",
        summary: "Scan and publish a syntax generation",
        request_schema: empty_request_schema,
        surfaces: &["api", "cli"],
        supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
        mcp_tool_name: None,
    },
    OperationDescriptor {
        id: "plan",
        summary: "Plan materialization without publishing a generation",
        request_schema: empty_request_schema,
        surfaces: &["api", "cli"],
        supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
        mcp_tool_name: None,
    },
];
