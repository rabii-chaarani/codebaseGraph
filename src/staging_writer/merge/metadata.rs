use super::*;
pub(super) fn merge_value(existing: &mut Value, incoming: Value) {
    if json_value_is_empty(existing) && !json_value_is_empty(&incoming) {
        *existing = incoming;
    }
}

fn json_value_is_empty(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(value) => value.is_empty(),
        Value::Array(value) => value.is_empty(),
        Value::Object(value) => value.is_empty(),
        Value::Bool(_) | Value::Number(_) => false,
    }
}
