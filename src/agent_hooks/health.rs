use super::*;
pub(super) fn health_summary(value: &Value) -> String {
    let health = value.pointer("/structuredContent").unwrap_or(value);
    let readable = health
        .get("graph_readable")
        .and_then(Value::as_bool)
        .map(|value| value.to_string())
        .unwrap_or_else(|| "unknown".to_string());
    let state = health
        .pointer("/refresh_status/state")
        .and_then(Value::as_str)
        .or_else(|| {
            health
                .pointer("/refresh_state/state")
                .and_then(Value::as_str)
        })
        .or_else(|| health.get("freshness").and_then(Value::as_str))
        .unwrap_or("unknown");
    truncate_chars(&format!("readable={readable}, freshness={state}"), 600)
}

pub(super) fn freshness_advisory(value: &Value) -> Option<String> {
    let health = value.pointer("/structuredContent").unwrap_or(value);
    let candidate = health
        .get("freshness")
        .and_then(|value| value.as_str())
        .or_else(|| {
            health
                .pointer("/refresh_status/state")
                .and_then(Value::as_str)
        })
        .or_else(|| {
            health
                .pointer("/refresh_state/state")
                .and_then(Value::as_str)
        })
        .unwrap_or("unknown");
    let normalized = candidate.to_ascii_lowercase();
    if matches!(
        normalized.as_str(),
        "pending" | "overdue" | "unknown" | "stale_or_unavailable"
    ) {
        Some(format!(
            "Graph freshness advisory: {candidate}; treat results as provisional."
        ))
    } else {
        None
    }
}
