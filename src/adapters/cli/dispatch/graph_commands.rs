use super::*;
pub(super) fn run<W: Write>(command: &str, args: &[String], stdout: &mut W) -> Result<(), String> {
    match command {
        "check-health" => health::run_graph_health(args, stdout),
        "schema" => catalog::schema(args, stdout),
        "syntax" => catalog::syntax(args, stdout),
        "query-helpers" => catalog::helpers(args, stdout),
        "codebase-architecture-queries" => catalog::architecture(args, stdout),
        "codebase-search" => search::run_graph_search(args, stdout),
        "codebase-context" => context::run_graph_context(args, stdout),
        "graph-query" => query::run_graph_query(args, stdout),
        _ => Err(format!(
            "unknown command: {command}\n\n{}",
            top_level_help()
        )),
    }
}
