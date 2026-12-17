use super::*;
pub(super) const OPERATIONS: [OperationDescriptor; 4] = [
    OperationDescriptor {
        id: "schema",
        summary: "Return graph schema catalog",
        request_schema: empty_request_schema,
        surfaces: &["api", "cli", "mcp"],
        supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
        mcp_tool_name: Some("graph_schema"),
    },
    OperationDescriptor {
        id: "syntax",
        summary: "Return a language syntax catalog",
        request_schema: syntax_request_schema,
        surfaces: &["api", "cli", "mcp"],
        supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
        mcp_tool_name: Some("graph_syntax"),
    },
    OperationDescriptor {
        id: "query-helpers",
        summary: "Return query helper catalog",
        request_schema: empty_request_schema,
        surfaces: &["api", "cli", "mcp"],
        supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
        mcp_tool_name: Some("graph_query_helpers"),
    },
    OperationDescriptor {
        id: "architecture-queries",
        summary: "Return architecture query catalog",
        request_schema: architecture_queries_request_schema,
        surfaces: &["api", "cli", "mcp"],
        supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
        mcp_tool_name: Some("graph_architecture_queries"),
    },
];
