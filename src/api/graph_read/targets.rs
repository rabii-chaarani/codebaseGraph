use super::*;
fn relation_type<'a>(
    schema: &'a serde_json::Value,
    relation: &str,
) -> Option<&'a serde_json::Value> {
    value_array(schema, "relation_types")
        .iter()
        .find(|value| value_str(value, "name") == relation)
}

fn types_for<'a>(relation_type: &'a serde_json::Value, key: &str) -> Vec<&'a str> {
    relation_type
        .get(key)
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(serde_json::Value::as_str)
        .collect::<Vec<_>>()
}
pub(super) fn types<'a>(
    schema: &'a serde_json::Value,
    relation: &str,
    direction: &str,
    node_type: &str,
) -> Vec<&'a str> {
    let Some(kind) = relation_type(schema, relation) else {
        return Vec::new();
    };
    let (from, to) = if direction == "outgoing" {
        ("source_types", "target_types")
    } else {
        ("target_types", "source_types")
    };
    if types_for(kind, from).contains(&node_type) {
        types_for(kind, to)
    } else {
        Vec::new()
    }
}
