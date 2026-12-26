use super::*;
pub(crate) fn serialize_health_block(payload: &serde_json::Value) -> String {
    let mut lines = vec![header(payload)];
    for key in [
        "repo_root",
        "database_path",
        "manifest_path",
        "storage_root",
    ] {
        lines.push(format!("{key} {}", block_value(value_str(payload, key))));
    }
    if let Some(remediation) = payload
        .get("remediation")
        .and_then(serde_json::Value::as_str)
    {
        lines.push(format!("remediation {}", block_value(remediation)));
    }
    if let Some(error) = payload.get("error").and_then(serde_json::Value::as_str) {
        lines.push(format!("error {}", block_value(error)));
    }
    append_refresh_health_lines(&mut lines, payload);
    append_maintenance_health_lines(&mut lines, payload);
    format!("{}\n", lines.join("\n"))
}
fn header(payload: &serde_json::Value) -> String {
    format!(
        "health ok={} database_exists={} manifest_exists={} graph_readable={} total_nodes={} storage_format={} writable={} active_generation={} active_generation_published_at_unix_ms={} pending_runs={} cleanup_pending={} physical_database_bytes={} logical_database_bytes={}",
        value_bool(payload, "ok"),
        value_bool(payload, "database_exists"),
        value_bool(payload, "manifest_exists"),
        value_bool(payload, "graph_readable"),
        count(payload,"total_nodes"),
        block_value(value_str(payload, "storage_format")),
        value_bool(payload, "writable"),
        block_value(value_str(payload, "active_generation")),
        block_optional_payload_scalar(payload, "active_generation_published_at_unix_ms"),
        count(payload,"pending_runs"),
        value_bool(payload, "cleanup_pending"),
        count(payload,"physical_database_bytes"),
        count(payload,"logical_database_bytes")
    )
}
pub(super) fn count(payload: &serde_json::Value, key: &str) -> u64 {
    payload
        .get(key)
        .and_then(serde_json::Value::as_u64)
        .unwrap_or_default()
}
