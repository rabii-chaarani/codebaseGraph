use super::RefreshStatus;
use crate::api::context::{DEFAULT_MAX_PARALLELISM, DEFAULT_SPILL_CHUNK_MIB};
use serde_json::json;

#[test]
fn refresh_status_serializes_with_the_existing_wire_shape() {
    let serialized = serde_json::to_value(RefreshStatus::default()).unwrap();
    assert_eq!(serialized["state"], "starting");
    assert_eq!(serialized["last_event_count"], 0);
    assert_eq!(serialized["phase_high_water_marks"], json!({}));
    assert_eq!(
        serialized["execution_settings"],
        json!({
            "max_parallelism": DEFAULT_MAX_PARALLELISM,
            "spill_chunk_mib": DEFAULT_SPILL_CHUNK_MIB,
        })
    );
    let mut expected = [
        "enabled",
        "task_alive",
        "state",
        "role",
        "leader_pid",
        "worker_pid",
        "backend",
        "effective_root",
        "refreshing",
        "pending",
        "last_refresh_unix_ms",
        "last_successful_reconciliation_unix_ms",
        "oldest_pending_unix_ms",
        "next_retry_unix_ms",
        "reconcile_interval_ms",
        "dirty_epoch",
        "reconciled_epoch",
        "last_error",
        "last_error_count",
        "last_retry_unix_ms",
        "last_event_count",
        "last_changed_paths",
        "last_rebuilt",
        "last_deleted",
        "last_database_written",
        "coalesced_event_count",
        "filtered_event_count",
        "overflow_count",
        "deduplicated_refresh_count",
        "last_noop_reason",
        "execution_settings",
        "phase_high_water_marks",
        "spill_bytes",
    ];
    expected.sort_unstable();
    let mut keys: Vec<_> = serialized
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(keys, expected);
    assert!(serialized.get("refreshing_epoch").is_none());
    assert!(serialized.get("blocked_retry_count").is_none());
}
