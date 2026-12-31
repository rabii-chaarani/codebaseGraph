use super::*;
pub(super) fn check(id: &str, args: &Value) -> Result<()> {
    let reverse = matches!(id, "references" | "impact") || args["direction"] == "incoming";
    match args.get("scope").and_then(Value::as_str) {
        None if !reverse => Ok(()),
        Some(path) if reverse && normalized(path) => Ok(()),
        _ => Err(invalid(
            "reverse reads require an explicit repository-relative scope, outgoing reads forbid it",
        )),
    }
}
fn normalized(path: &str) -> bool {
    path == "."
        || (!path.contains(['\\', ':', '\0'])
            && path.split('/').all(|part| !matches!(part, "" | "." | "..")))
}
