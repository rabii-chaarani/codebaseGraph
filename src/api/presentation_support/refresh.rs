use super::*;
pub(super) fn append_refresh_health_lines(lines: &mut Vec<String>, payload: &serde_json::Value) {
    let Some(refresh) = payload
        .get("refresh_health")
        .and_then(serde_json::Value::as_object)
        .or_else(|| {
            payload
                .get("refresh")
                .and_then(serde_json::Value::as_object)
        })
    else {
        return;
    };

    freshness(lines, payload, refresh);
    lines.push(format!(
        "refresh state={} task_alive={} root={} last_success={} pending={} retry={}",
        block_value(value_str_map(refresh, "state")),
        value_bool_or_unknown(refresh, "task_alive"),
        block_value(refresh_root(refresh, payload)),
        block_optional_scalar(refresh, "last_successful_reconciliation_unix_ms"),
        value_bool_or_unknown(refresh, "pending"),
        block_optional_scalar(refresh, "next_retry_unix_ms")
    ));
    errors(lines, refresh);
}
fn freshness(
    lines: &mut Vec<String>,
    payload: &serde_json::Value,
    refresh: &serde_json::Map<String, serde_json::Value>,
) {
    let freshness = payload
        .get("freshness")
        .and_then(serde_json::Value::as_str)
        .or_else(|| refresh.get("freshness").and_then(serde_json::Value::as_str))
        .unwrap_or("unknown");
    let readiness = payload
        .get("refresh_readiness")
        .and_then(serde_json::Value::as_str)
        .or_else(|| refresh.get("readiness").and_then(serde_json::Value::as_str))
        .unwrap_or("unknown");
    lines.push(format!(
        "refresh_freshness={} refresh_readiness={}",
        block_value(freshness),
        block_value(readiness)
    ));
}
fn refresh_root<'a>(
    refresh: &'a serde_json::Map<String, serde_json::Value>,
    payload: &'a serde_json::Value,
) -> &'a str {
    let root = value_str_map(refresh, "effective_root");
    if root.is_empty() {
        value_str(payload, "repo_root")
    } else {
        root
    }
}
fn errors(lines: &mut Vec<String>, refresh: &serde_json::Map<String, serde_json::Value>) {
    if let Some(error) = refresh
        .get("last_error")
        .and_then(serde_json::Value::as_str)
    {
        if !error.is_empty() {
            lines.push(format!("last_error {}", block_value(error)));
        }
    }
}
