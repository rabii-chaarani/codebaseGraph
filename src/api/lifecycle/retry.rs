pub(crate) fn is_retryable_refresh_failure(error: &str) -> bool {
    let normalized = error.to_ascii_lowercase();
    let source_changed = serde_json::from_str::<serde_json::Value>(error)
        .ok()
        .and_then(|value| {
            value
                .get("error")
                .and_then(serde_json::Value::as_str)
                .map(str::to_string)
        })
        .is_some_and(|kind| kind == "source_changed");
    source_changed
        || normalized.contains("syntax sources or selection changed")
        || normalized.contains("managed_state_busy")
        || error == "managed_refresh_snapshot_unconfirmed"
        || normalized.contains("materialization worker exited")
        || normalized.contains("worker process exited")
        || normalized.contains("worker disconnected")
}
