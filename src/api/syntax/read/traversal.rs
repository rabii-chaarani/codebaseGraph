use super::*;
use graph_read::semantic;
pub(super) fn run(
    s: &SyntaxSnapshot,
    target: SemanticTarget<'_>,
    args: &Value,
    id: &str,
) -> Result<Value> {
    // Validation already bounds these positive integers in the common schema.
    let option = |key: &str, default| args[key].as_u64().unwrap_or(default) as usize;
    let (depth, limit, max) = (
        option("depth", 1),
        option("limit", 50),
        option("max_files", 50),
    );
    match args["scope"].as_str() {
        Some(scope) => semantic::reverse(s, target, scope, id == "calls", depth, limit, max),
        None => semantic::calls(s, target, depth, limit, max),
    }
    .map_err(failure)
}
