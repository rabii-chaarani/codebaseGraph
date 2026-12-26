use super::*;
pub(super) fn consume(
    args: &[String],
    index: usize,
    query: &mut Option<String>,
) -> Result<usize, String> {
    match args[index].as_str() {
        "--snippet-context-lines" | "--context" | "--output" => {
            required_arg(args, index, &args[index])?;
            Ok(2)
        }
        "--include-snippets"
        | "--no-semantic"
        | "--no-confidence"
        | "--include-evidence"
        | "--no-refresh"
        | "--include-structured-content" => Ok(1),
        other if other.starts_with('-') => Err(format!(
            "unknown codebase-search option: {other}\n\n{}",
            graph_search_help()
        )),
        value => {
            if query.is_some() {
                return Err("codebase-search accepts exactly one query".to_string());
            }
            *query = Some(value.to_string());
            Ok(1)
        }
    }
}
