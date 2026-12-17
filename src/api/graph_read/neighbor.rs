use super::*;
pub(super) fn payload(
    row: &[Value],
    direction: &str,
    relation: &str,
    neighbor_type: &str,
) -> serde_json::Value {
    let label = value_to_string(row.get(1));
    let label = if label.is_empty() {
        value_to_string(row.get(2))
    } else {
        label
    };
    let summary = value_to_string(row.get(6));
    let mut payload = json!({
        "direction": direction,
        "relation": relation,
        "layer": if neighbor_type == "SyntaxCapture" { "syntax" } else { "semantic" },
        "type": neighbor_type,
        "label": label.clone(),
        "path": value_to_string(row.get(3)),
        "span": span_json(value_to_i64(row.get(4)), value_to_i64(row.get(5))),
        "id": value_to_string(row.first()),
    });
    if !summary.is_empty() && summary != label {
        payload["summary"] = json!(summary);
    }
    evidence::annotate(&mut payload, row, relation);
    payload
}
