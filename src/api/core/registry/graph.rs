use super::*;
pub(super) const OPERATIONS: [OperationDescriptor; 5] = [
    OperationDescriptor {
        id: "health",
        summary: "Check codebase graph and manifest availability",
        request_schema: health_request_schema,
        surfaces: &["api", "cli", "mcp"],
        supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
        mcp_tool_name: Some("graph_health"),
    },
    OperationDescriptor {
        id: "search",
        summary: "Search for code graph entities",
        request_schema: search_request_schema,
        surfaces: &["api", "cli", "mcp"],
        supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
        mcp_tool_name: Some("graph_search"),
    },
    OperationDescriptor {
        id: "context",
        summary: "Return graph context for matches or explicit nodes",
        request_schema: context_request_schema,
        surfaces: &["api", "cli", "mcp"],
        supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
        mcp_tool_name: Some("graph_context"),
    },
    OperationDescriptor {
        id: "query",
        summary: "Execute read-only graph query",
        request_schema: query_request_schema,
        surfaces: &["api", "cli", "mcp"],
        supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
        mcp_tool_name: Some("graph_query"),
    },
    OperationDescriptor {
        id: "change_impact",
        summary: "Inspect likely change impact via incoming and outgoing semantic relationships. Supply query or both node_id and node_type. Results are candidates, not proof of breakage.",
        request_schema: impact_request_schema,
        surfaces: &["mcp"],
        supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
        mcp_tool_name: Some("graph_change_impact"),
    },
];
