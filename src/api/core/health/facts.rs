use super::*;
type Status = serde_json::Map<String, serde_json::Value>;
impl<'a> RefreshHealthFacts<'a> {
    pub(super) fn parse(status: &'a Status, graph_readable: bool) -> Self {
        let state = status
            .get("state")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("unknown");
        let task_alive = status
            .get("task_alive")
            .and_then(serde_json::Value::as_bool);
        let enabled = status.get("enabled").and_then(serde_json::Value::as_bool);
        let pending = status.get("pending").and_then(serde_json::Value::as_bool);
        let dirty_epoch = value_u128(status.get("dirty_epoch"));
        let reconciled_epoch = value_u128(status.get("reconciled_epoch"));
        let last_success = value_u128(status.get("last_successful_reconciliation_unix_ms"));
        let has_pending_epoch = dirty_epoch
            .zip(reconciled_epoch)
            .is_some_and(|(dirty, reconciled)| dirty > reconciled);
        let pending_work = pending.unwrap_or(false) || has_pending_epoch;
        Self {
            graph_readable,
            state,
            enabled,
            task_alive,
            pending: pending_work,
            dirty_epoch,
            reconciled_epoch,
            last_success,
            has_error: has_error(status),
            interval_unix_ms: refresh_interval_unix_ms(status),
        }
    }
}
fn has_error(status: &Status) -> bool {
    status
        .get("last_error")
        .and_then(serde_json::Value::as_str)
        .filter(|error| !error.is_empty())
        .is_some()
}
fn refresh_interval_unix_ms(status: &serde_json::Map<String, serde_json::Value>) -> Option<u128> {
    value_u128(status.get("reconcile_interval_ms"))
}

fn value_u128(value: Option<&serde_json::Value>) -> Option<u128> {
    match value {
        Some(serde_json::Value::Number(value)) => value.as_u64().map(u128::from),
        Some(serde_json::Value::String(value)) => value.parse().ok(),
        _ => None,
    }
}
