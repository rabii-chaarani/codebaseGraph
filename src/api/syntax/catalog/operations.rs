use super::fields::{context, language, limit, target, text};
use super::*;
fn descriptor(
    id: &'static str,
    name: &'static str,
    summary: &'static str,
    request_schema: fn() -> Value,
) -> OperationDescriptor {
    OperationDescriptor {
        id,
        summary,
        request_schema,
        surfaces: &["api", "cli", "mcp"],
        supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
        mcp_tool_name: Some(name),
    }
}
pub(crate) fn descriptors() -> impl Iterator<Item = OperationDescriptor> {
    metadata()
        .into_iter()
        .chain(reads())
        .chain([calls(), impact(), references(), resolve()])
}
fn metadata() -> [OperationDescriptor; 4] {
    [
        descriptor(
            "health",
            "graph_health",
            "Inspect syntax generation, diagnostics and source freshness",
            || json!({}),
        ),
        descriptor(
            "schema",
            "graph_schema",
            "List available grammars and syntax identity fields",
            || json!({}),
        ),
        descriptor(
            "query-helpers",
            "graph_query_helpers",
            "Show a native Tree-sitter pattern",
            || json!({}),
        ),
        descriptor(
            "syntax",
            "graph_syntax",
            "List native grammar node types",
            || json!({"language":language()}),
        ),
    ]
}
fn reads() -> [OperationDescriptor; 3] {
    [
        descriptor(
            "search",
            "graph_search",
            "Find indexed syntax by keyword or exact filters",
            || json!({"query":text(),"kind":text(),"label":text(),"path":text(),"limit":limit()}),
        ),
        descriptor(
            "context",
            "graph_context",
            "Navigate a node_id or locate the node enclosing a path and byte",
            context,
        ),
        descriptor(
            "query",
            "graph_query",
            "Run a native Tree-sitter pattern on verified source",
            || json!({"language":language(),"query":text(),"path":text(),"limit":limit()}),
        ),
    ]
}

fn semantic(
    id: &'static str,
    name: &'static str,
    summary: &'static str,
    schema: fn() -> Value,
) -> OperationDescriptor {
    let mut op = descriptor(id, name, summary, schema);
    op.surfaces = &["api", "mcp"];
    op
}
fn resolve() -> OperationDescriptor {
    semantic(
        "resolve",
        "graph_resolve",
        "Resolve an indexed lexical binding by node_id or path and byte",
        target,
    )
}
fn calls() -> OperationDescriptor {
    semantic(
        "calls",
        "graph_calls",
        "Trace direct function calls in an indexed snapshot",
        super::fields::calls,
    )
}
fn references() -> OperationDescriptor {
    semantic(
        "references",
        "graph_references",
        "Find scoped references to an indexed declaration",
        super::fields::references,
    )
}

fn impact() -> OperationDescriptor {
    semantic(
        "impact",
        "graph_impact",
        "Summarize potential impact through verified incoming calls",
        super::fields::impact,
    )
}
