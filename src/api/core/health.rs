mod available;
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

#[cfg(test)]
#[test]
fn missing_refresh_preserves_unknown_pending() {
    let data = refresh::refresh_health_payload(None, true, 0);
    assert!(data["pending"].is_null());
    assert_eq!(data["freshness"], "unknown");
}
