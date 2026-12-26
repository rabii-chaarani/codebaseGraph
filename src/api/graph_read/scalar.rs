use super::*;
pub(super) fn to_json(value: Value) -> serde_json::Value {
    match value {
        Value::Null(_) => serde_json::Value::Null,
        Value::Bool(value) => json!(value),
        other => json!(other.to_string()),
    }
}
