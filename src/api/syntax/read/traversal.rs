use super::*;
pub(super) fn run(s: &SyntaxSnapshot, target: SemanticTarget<'_>, args: &Value) -> Result<Value> {
    // Validation already bounds these positive integers in the common schema.
    let option = |key: &str, default| args[key].as_u64().unwrap_or(default) as usize;
    graph_read::semantic::calls(
        s,
        target,
        option("depth", 1),
        option("limit", 50),
        option("max_files", 50),
    )
    .map_err(failure)
}
