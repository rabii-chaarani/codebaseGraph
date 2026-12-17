use super::*;
pub(crate) fn serialize_search_block(payload: &serde_json::Value) -> String {
    let results = value_array(payload, "results");
    let mut lines = vec![format!(
        "q {} layer={}",
        block_value(value_str(payload, "query")),
        block_value(value_str(payload, "layer"))
    )];
    let mut current_path: Option<String> = None;
    for result in results {
        file(&mut lines, &mut current_path, result);
        lines.push(hit(result));
    }
    format!("{}\n", lines.join("\n"))
}
fn hit(result: &serde_json::Value) -> String {
    let mut result_parts = vec![
        format!("- {}", value_str(result, "type")),
        block_value(value_str(result, "label")),
        block_span(result.get("span")),
    ];
    if let Some(rank_score) = result.get("rank_score").and_then(serde_json::Value::as_f64) {
        result_parts.push(format!("rank_score={rank_score:.2}"));
    }
    if let Some(id) = result.get("id").and_then(serde_json::Value::as_str) {
        result_parts.push(format!("id={}", block_value(id)));
    }
    let layer = value_str(result, "layer");
    if !layer.is_empty() {
        result_parts.push(format!("layer={}", block_value(layer)));
    }
    let summary = value_str(result, "summary");
    if !summary.is_empty() && summary != value_str(result, "label") {
        result_parts.push(format!("summary={}", block_value(summary)));
    }
    result_parts.join(" ")
}
