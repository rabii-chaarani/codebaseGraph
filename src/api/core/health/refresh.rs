use super::*;
pub(in crate::api::core) fn refresh_health_payload(
    refresh_status: Option<&serde_json::Value>,
    graph_readable: bool,
    now_unix_ms: u128,
) -> serde_json::Value {
    let Some(status) = refresh_status.and_then(serde_json::Value::as_object) else {
        return unknown();
    };
    let facts = RefreshHealthFacts::parse(status, graph_readable);
    let readiness = readiness::refresh_readiness(facts.state, facts.enabled, facts.task_alive);
    let freshness = freshness::refresh_freshness(&facts, now_unix_ms);
    let field = |key: &str| status.get(key).cloned().unwrap_or(serde_json::Value::Null);
    json!({
        "freshness": freshness,
        "readiness": readiness,
        "state": facts.state,
        "task_alive": facts.task_alive,
        "effective_root": field("effective_root"),
        "last_successful_reconciliation_unix_ms": field("last_successful_reconciliation_unix_ms"),
        "oldest_pending_unix_ms": field("oldest_pending_unix_ms"),
        "next_retry_unix_ms": field("next_retry_unix_ms"),
        "pending": facts.pending,
        "dirty_epoch": field("dirty_epoch"),
        "reconciled_epoch": field("reconciled_epoch"),
        "last_error": field("last_error"),
    })
}
fn unknown() -> serde_json::Value {
    json!({
        "freshness": "unknown",
        "readiness": "unknown",
        "state": "unknown",
        "task_alive": null,
        "effective_root": null,
        "last_successful_reconciliation_unix_ms": null,
        "oldest_pending_unix_ms": null,
        "next_retry_unix_ms": null,
        "pending": null,
        "dirty_epoch": null,
        "reconciled_epoch": null,
        "last_error": null,
    })
}
