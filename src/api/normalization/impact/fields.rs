use serde_json::Value;

pub(super) fn valid_field(key: &str, value: &Value) -> bool {
    match key {
        "query" | "node_id" | "node_type" | "detail" => {
            value.as_str().is_some_and(|s| !s.trim().is_empty())
        }
        "limit" | "budget" | "context_limit" | "max_depth" => {
            value.as_u64().is_some_and(|v| usize::try_from(v).is_ok())
        }
        "include_structured_content" => value.is_boolean(),
        "output_format" => matches!(value.as_str(), Some("json" | "block")),
        _ => false,
    }
}
