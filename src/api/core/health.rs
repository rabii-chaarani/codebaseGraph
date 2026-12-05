use crate::api::context::RepoRuntime;
use crate::api::contracts::{ApiError, HealthRequest, OperationResponse};
use crate::api::graph_read::count_graph_nodes;
use crate::storage::layout::sidecars::direct_bundle_paths;
use serde_json::json;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) fn execute_health(
    request: &HealthRequest,
    runtime: &RepoRuntime,
) -> Result<OperationResponse, ApiError> {
    let output_format = request.output_format;

    let mut graph_readable = false;
    let mut total_nodes = 0_u64;
    let mut error_message = None;
    let database_exists = runtime.db_path.exists();
    let manifest_exists = runtime.manifest_path.exists();
    let physical_database_bytes = physical_database_bytes(runtime);
    let logical_database_bytes = logical_database_bytes(runtime);

    if database_exists {
        match count_graph_nodes(&runtime.db_path) {
            Ok(count) => {
                graph_readable = true;
                total_nodes = count;
            }
            Err(error) => {
                error_message = Some(error);
            }
        }
    } else {
        error_message = Some(format!(
            "database file does not exist: {}",
            runtime.db_path.display()
        ));
    }

    let refresh_health = refresh_health_payload(
        request.refresh_status.as_ref(),
        graph_readable,
        unix_time_millis(),
    );
    let active_generation_published_at_unix_ms = runtime
        .active_read
        .as_ref()
        .and_then(|snapshot| (snapshot.published_at_ms > 0).then_some(snapshot.published_at_ms));

    let payload = json!({
        "ok": graph_readable,
        "repo_root": runtime.repo_root,
        "database_path": runtime.db_path,
        "manifest_path": runtime.manifest_path,
        "storage_root": runtime.storage_root,
        "database_exists": database_exists,
        "manifest_exists": manifest_exists,
        "graph_readable": graph_readable,
        "total_nodes": total_nodes,
        "storage_format": runtime.storage_format(),
        "writable": runtime.writable,
        "active_generation": runtime.active_generation,
        "active_generation_published_at_unix_ms": active_generation_published_at_unix_ms,
        "pending_runs": runtime.pending_runs,
        "cleanup_pending": runtime.cleanup_pending,
        "physical_database_bytes": physical_database_bytes,
        "logical_database_bytes": logical_database_bytes,
        "remediation": runtime.remediation(),
        "error": error_message,
        "refresh": request.refresh_status,
        "freshness": refresh_health["freshness"].clone(),
        "refresh_readiness": refresh_health["readiness"].clone(),
        "refresh_health": refresh_health,
        "maintenance": maintenance_health_payload(&crate::protocol::MaintenanceSummary::default()),
    });
    Ok(OperationResponse::from_payload(
        "health",
        output_format,
        payload,
    ))
}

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

pub(super) fn refresh_health_payload(
    refresh_status: Option<&serde_json::Value>,
    graph_readable: bool,
    now_unix_ms: u128,
) -> serde_json::Value {
    let Some(status) = refresh_status.and_then(serde_json::Value::as_object) else {
        return json!({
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
        });
    };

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
    let last_error = status
        .get("last_error")
        .and_then(serde_json::Value::as_str)
        .filter(|error| !error.is_empty());

    let readiness = refresh_readiness(state, enabled, task_alive);
    let freshness = refresh_freshness(
        &RefreshHealthFacts {
            graph_readable,
            state,
            enabled,
            task_alive,
            pending: pending_work,
            dirty_epoch,
            reconciled_epoch,
            last_success,
            has_error: last_error.is_some(),
            interval_unix_ms: refresh_interval_unix_ms(status),
        },
        now_unix_ms,
    );

    json!({
        "freshness": freshness,
        "readiness": readiness,
        "state": state,
        "task_alive": task_alive,
        "effective_root": status.get("effective_root").cloned().unwrap_or(serde_json::Value::Null),
        "last_successful_reconciliation_unix_ms": status
            .get("last_successful_reconciliation_unix_ms")
            .cloned()
            .unwrap_or(serde_json::Value::Null),
        "oldest_pending_unix_ms": status
            .get("oldest_pending_unix_ms")
            .cloned()
            .unwrap_or(serde_json::Value::Null),
        "next_retry_unix_ms": status
            .get("next_retry_unix_ms")
            .cloned()
            .unwrap_or(serde_json::Value::Null),
        "pending": pending_work,
        "dirty_epoch": status.get("dirty_epoch").cloned().unwrap_or(serde_json::Value::Null),
        "reconciled_epoch": status
            .get("reconciled_epoch")
            .cloned()
            .unwrap_or(serde_json::Value::Null),
        "last_error": status.get("last_error").cloned().unwrap_or(serde_json::Value::Null),
    })
}

fn refresh_readiness(state: &str, enabled: Option<bool>, task_alive: Option<bool>) -> &'static str {
    if enabled == Some(false) || matches!(state, "disabled" | "off") {
        return "disabled";
    }
    match state {
        "running" => match task_alive {
            Some(true) => "ready",
            Some(false) => "stopped",
            None => "unknown",
        },
        "starting" => "starting",
        "retrying" => "retrying",
        "blocked" => "blocked",
        "standby" => "standby",
        "stopped" => "stopped",
        _ => "unknown",
    }
}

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

fn refresh_freshness(facts: &RefreshHealthFacts<'_>, now_unix_ms: u128) -> &'static str {
    if !facts.graph_readable
        || facts.enabled == Some(false)
        || !matches!(facts.state, "running")
        || facts.task_alive != Some(true)
        || facts.has_error
    {
        return "unknown";
    }
    if facts.pending {
        return "pending";
    }
    let (Some(dirty), Some(reconciled), Some(last_success)) = (
        facts.dirty_epoch,
        facts.reconciled_epoch,
        facts.last_success,
    ) else {
        return "unknown";
    };
    if reconciled < dirty {
        return "pending";
    }
    if last_success > now_unix_ms {
        return "unknown";
    }
    if let Some(interval) = facts.interval_unix_ms {
        if now_unix_ms > last_success.saturating_add(interval) {
            return "overdue";
        }
    }
    "current"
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

fn physical_database_bytes(runtime: &RepoRuntime) -> u64 {
    if let Some(active_read) = runtime.active_read.as_ref() {
        return active_read.physical_size_bytes;
    }
    physical_bundle_bytes(&runtime.db_path, &runtime.manifest_path)
}

fn logical_database_bytes(runtime: &RepoRuntime) -> u64 {
    if let Some(active_read) = runtime.active_read.as_ref() {
        active_read.logical_size_bytes
    } else {
        logical_bundle_bytes(&runtime.db_path, &runtime.manifest_path)
    }
}

fn physical_bundle_bytes(db_path: &Path, manifest_path: &Path) -> u64 {
    bundle_paths(db_path, manifest_path)
        .into_iter()
        .map(|path| allocated_or_len(&path))
        .sum()
}

fn logical_bundle_bytes(db_path: &Path, manifest_path: &Path) -> u64 {
    bundle_paths(db_path, manifest_path)
        .into_iter()
        .map(|path| file_len(&path))
        .sum()
}

fn bundle_paths(db_path: &Path, manifest_path: &Path) -> Vec<std::path::PathBuf> {
    let mut paths = direct_bundle_paths(db_path);
    paths.push(manifest_path.to_path_buf());
    paths
}

fn file_len(path: &Path) -> u64 {
    fs::symlink_metadata(path)
        .ok()
        .filter(|metadata| !metadata.file_type().is_symlink() && metadata.is_file())
        .map(|metadata| metadata.len())
        .unwrap_or(0)
}

#[cfg(unix)]
fn allocated_or_len(path: &Path) -> u64 {
    use std::os::unix::fs::MetadataExt;

    fs::symlink_metadata(path)
        .ok()
        .filter(|metadata| !metadata.file_type().is_symlink() && metadata.is_file())
        .map(|metadata| {
            let allocated = metadata.blocks().saturating_mul(512);
            if allocated == 0 {
                metadata.len()
            } else {
                allocated
            }
        })
        .unwrap_or(0)
}

#[cfg(not(unix))]
fn allocated_or_len(path: &Path) -> u64 {
    file_len(path)
}
