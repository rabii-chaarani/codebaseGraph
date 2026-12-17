use super::*;
pub(super) fn order_context_rows(
    mut context: Vec<serde_json::Value>,
    options: &GraphSearchRequest,
) -> Vec<serde_json::Value> {
    if options.layer != "semantic" {
        context.sort_by(|left, right| {
            let left_syntax_child = value_str(left, "relation") == "SyntaxChild";
            let right_syntax_child = value_str(right, "relation") == "SyntaxChild";
            match (left_syntax_child, right_syntax_child) {
                (true, true) => left
                    .get("child_index")
                    .and_then(serde_json::Value::as_i64)
                    .cmp(&right.get("child_index").and_then(serde_json::Value::as_i64))
                    .then_with(|| value_str(left, "id").cmp(value_str(right, "id"))),
                (true, false) => std::cmp::Ordering::Less,
                (false, true) => std::cmp::Ordering::Greater,
                (false, false) => std::cmp::Ordering::Equal,
            }
        });
    }
    context
}
