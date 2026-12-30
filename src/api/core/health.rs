use serde_json::json;
use std::time::{SystemTime, UNIX_EPOCH};
mod available;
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

fn attach_refresh(payload: &mut serde_json::Value, state: &super::RefreshState) {
    let status = state.as_json();
    let readable = payload["graph_readable"] == true;
    payload["refresh_health"] = refresh_health_payload(Some(&status), readable, unix_time_millis());
    payload["refresh"] = status;
}

impl super::ApiCore {
    // Only cached status belongs here. Reads never initiate collection.
    pub(super) fn attach_health(&self, payload: &mut serde_json::Value) {
        use crate::storage::maintenance::MaintenanceProjection;
        if let Some(state) = self.refresh.as_deref() {
            attach_refresh(payload, state);
        }
        let projection = self
            .maintenance
            .as_ref()
            .map(|client| client.projection())
            .or_else(|| {
                self.maintenance_unavailable
                    .map(MaintenanceProjection::unavailable)
            });
        if let Some(projection) = projection {
            payload["maintenance"] = json!(projection.summary);
        }
    }
}

#[cfg(test)]
#[test]
fn missing_refresh_preserves_unknown_pending() {
    let data = refresh::refresh_health_payload(None, true, 0);
    assert!(data["pending"].is_null());
    assert_eq!(data["freshness"], "unknown");
}
