use super::*;

#[path = "syntax.rs"]
mod syntax;

pub(super) fn run<W: Write>(command: &str, args: &[String], stdout: &mut W) -> Result<(), String> {
    if crate::api::syntax_v6() {
        syntax::run(command, args, stdout)
    } else {
        run_legacy(command, args, stdout)
    }
}

fn run_legacy(command: &str, args: &[String], stdout: &mut impl Write) -> Result<(), String> {
    match command {
        "check-health" => health::run_graph_health(args, stdout),
        "schema" => catalog::schema(args, stdout),
        "syntax" => catalog::syntax(args, stdout),
        "query-helpers" => catalog::helpers(args, stdout),
        "codebase-architecture-queries" => catalog::architecture(args, stdout),
        "codebase-search" => search::run_graph_search(args, stdout),
        "codebase-context" => context::run_graph_context(args, stdout),
        "graph-query" => query::run_graph_query(args, stdout),
        _ => Err(unknown_command(command)),
    }
}

fn unknown_command(command: &str) -> String {
    format!("unknown command: {command}\n\n{}", top_level_help())
}
