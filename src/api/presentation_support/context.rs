use super::*;
pub(crate) fn serialize_context_block(payload: &serde_json::Value) -> String {
    let mut lines = vec![format!(
        "context {} id={} layer={} profile={}",
        value_str(payload, "node_type"),
        block_value(value_str(payload, "node_id")),
        block_value(value_str(payload, "layer")),
        block_value(value_str(payload, "profile"))
    )];
    let mut current_path: Option<String> = None;
    for context in value_array(payload, "context") {
        file(&mut lines, &mut current_path, context);
        lines.push(entry(context));
    }
    format!("{}\n", lines.join("\n"))
}
fn entry(context: &serde_json::Value) -> String {
    let mut parts = vec![
        value_str(context, "direction").to_string(),
        value_str(context, "relation").to_string(),
        value_str(context, "type").to_string(),
        block_value(value_str(context, "label")),
        block_span(context.get("span")),
    ];
    let summary = value_str(context, "summary");
    if !summary.is_empty() && summary != value_str(context, "label") {
        parts.push(format!("summary={}", block_value(summary)));
    }
    if let Some(field_name) = context
        .get("field_name")
        .and_then(serde_json::Value::as_str)
    {
        parts.push(format!("field_name={}", block_value(field_name)));
    }
    if let Some(child_index) = context
        .get("child_index")
        .and_then(serde_json::Value::as_i64)
    {
        parts.push(format!("child_index={child_index}"));
    }
    parts.join(" ").trim_end().to_string()
}
