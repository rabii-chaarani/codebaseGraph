use super::block_value;
pub(super) use crate::api::catalog::support::{value_array, value_str};
pub(super) fn value_bool(payload: &serde_json::Value, key: &str) -> bool {
    payload
        .get(key)
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false)
}

pub(super) fn csv_names(values: &[serde_json::Value]) -> String {
    values
        .iter()
        .filter_map(|value| value.get("name").and_then(serde_json::Value::as_str))
        .map(block_value)
        .collect::<Vec<_>>()
        .join(",")
}

pub(super) fn csv_values(value: Option<&serde_json::Value>) -> String {
    value
        .and_then(serde_json::Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(serde_json::Value::as_str)
                .map(block_value)
                .collect::<Vec<_>>()
                .join(",")
        })
        .unwrap_or_default()
}
