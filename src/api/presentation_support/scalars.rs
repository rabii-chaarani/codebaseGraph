use super::*;
pub(super) fn value_str_map<'a>(
    value: &'a serde_json::Map<String, serde_json::Value>,
    key: &str,
) -> &'a str {
    value
        .get(key)
        .and_then(serde_json::Value::as_str)
        .unwrap_or("")
}

pub(super) fn value_bool_or_unknown(
    value: &serde_json::Map<String, serde_json::Value>,
    key: &str,
) -> &'static str {
    value
        .get(key)
        .and_then(serde_json::Value::as_bool)
        .map(|value| if value { "true" } else { "false" })
        .unwrap_or("unknown")
}

pub(super) fn block_optional_scalar(
    value: &serde_json::Map<String, serde_json::Value>,
    key: &str,
) -> String {
    scalar(value.get(key))
}
pub(super) fn block_optional_payload_scalar(payload: &serde_json::Value, key: &str) -> String {
    scalar(payload.get(key))
}
fn scalar(item: Option<&serde_json::Value>) -> String {
    match item {
        None | Some(serde_json::Value::Null) => "null".to_string(),
        Some(serde_json::Value::String(value)) => block_value(value),
        Some(value) => value.to_string(),
    }
}
