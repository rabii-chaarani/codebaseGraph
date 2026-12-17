mod graph;
mod help;
pub(in crate::adapters::cli) use graph::*;
pub(crate) use help::*;
pub(in crate::adapters::cli) fn metadata_help(command_name: &str) -> &'static str {
    match command_name {
        "schema" => graph_schema_help(),
        "syntax" => graph_syntax_help(),
        "query-helpers" => graph_query_helpers_help(),
        "codebase-architecture-queries" => graph_architecture_queries_help(),
        "codebase-search" => graph_search_help(),
        "codebase-context" => graph_context_help(),
        _ => "codebase-graph metadata command",
    }
}
