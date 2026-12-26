use super::*;
pub(super) fn annotate(payload: &mut serde_json::Value, row: &[Value], relation: &str) {
    let edge_id = value_to_string(row.get(7));
    if !edge_id.is_empty() {
        payload["evidence_path"] = json!({
            "chain": format!("{}:{}->{}", relation, value_to_string(row.get(9)), value_to_string(row.get(10)))
        });
    }
    if relation == "SyntaxChild" {
        let field_name = value_to_string(row.get(13));
        if !field_name.is_empty() {
            payload["field_name"] = json!(field_name);
        }
        if let Some(child_index) = value_to_i64(row.get(14)) {
            payload["child_index"] = json!(child_index);
        }
    }
}
