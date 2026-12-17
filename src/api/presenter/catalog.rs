use super::*;
pub(super) fn render(operation: &str, payload: &serde_json::Value) -> String {
    match operation {
        "schema" => serialize_schema_block(payload),
        "syntax" => serialize_syntax_block(payload),
        "query-helpers" => serialize_query_helpers_block(payload),
        "architecture-queries" => serialize_architecture_queries_block(payload),
        "uninstall" => serialize_uninstall_block(payload),
        _ => serde_json::to_string_pretty(payload).unwrap_or_else(|_| String::new()),
    }
}
