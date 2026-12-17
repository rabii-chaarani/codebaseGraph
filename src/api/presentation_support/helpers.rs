use super::*;
pub(crate) fn serialize_query_helpers_block(payload: &serde_json::Value) -> String {
    let helpers = value_array(payload, "query_helpers");
    let mut lines = vec![format!("query_helpers count={}", helpers.len())];
    for helper in helpers {
        append_query_spec_lines(&mut lines, helper, "");
    }
    format!("{}\n", lines.join("\n"))
}

pub(crate) fn serialize_architecture_queries_block(payload: &serde_json::Value) -> String {
    let groups = value_array(payload, "groups");
    let mut lines = vec![format!(
        "architecture_queries workflow={} execution_tool={} groups={}",
        block_value(value_str(payload, "workflow")),
        block_value(value_str(payload, "execution_tool")),
        groups.len()
    )];
    let recommended_order = csv_values(payload.get("recommended_order"));
    if !recommended_order.is_empty() {
        lines.push(format!("recommended_order {recommended_order}"));
    }
    for group in groups {
        lines.push(format!(
            "group {} goal={}",
            block_value(value_str(group, "name")),
            block_value(value_str(group, "goal"))
        ));
        for query in value_array(group, "queries") {
            append_query_spec_lines(&mut lines, query, "  ");
        }
    }
    format!("{}\n", lines.join("\n"))
}
