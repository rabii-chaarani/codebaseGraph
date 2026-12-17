mod allocation;
mod available;
mod payload;
use crate::api::context::RepoRuntime;
use crate::api::contracts::{ApiError, HealthRequest, OperationResponse};
use crate::api::graph_read::count_graph_nodes;
use crate::storage::layout::sidecars::direct_bundle_paths;
use serde_json::json;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

mod report;
pub(super) use report::*;
mod sizes;
use sizes::*;

// Only compact cached summaries belong on this path; never scan an inventory.
pub(super) fn maintenance_health_payload(
    summary: &crate::protocol::MaintenanceSummary,
) -> serde_json::Value {
    serde_json::to_value(summary).expect("maintenance summary contains only serializable values")
}

fn unix_time_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or_default()
}

mod facts;
mod freshness;
mod readiness;
mod refresh;
pub(super) use refresh::refresh_health_payload;
struct RefreshHealthFacts<'a> {
    graph_readable: bool,
    state: &'a str,
    enabled: Option<bool>,
    task_alive: Option<bool>,
    pending: bool,
    dirty_epoch: Option<u128>,
    reconciled_epoch: Option<u128>,
    last_success: Option<u128>,
    has_error: bool,
    interval_unix_ms: Option<u128>,
}

#[cfg(test)]
#[test]
fn missing_refresh_preserves_unknown_pending() {
    let data = refresh::refresh_health_payload(None, true, 0);
    assert!(data["pending"].is_null());
    assert_eq!(data["freshness"], "unknown");
}

#[cfg(test)]
#[test]
fn missing_database_names_the_path() {
    assert_eq!(
        report::count(Path::new("db"), false).unwrap_err(),
        "database file does not exist: db"
    );
}
