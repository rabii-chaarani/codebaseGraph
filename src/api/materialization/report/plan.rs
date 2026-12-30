use super::*;
fn skipped(response: &NativeSyntaxMaterializationResponse) -> Vec<String> {
    let mut paths = response.diff.unchanged.clone();
    paths.extend(
        response
            .diagnostics
            .iter()
            .filter_map(|s| s.strip_prefix("Skipped file: ").map(str::to_owned)),
    );
    paths.sort();
    paths
}
pub(super) fn ignored(diagnostics: &[String]) -> Vec<String> {
    diagnostics
        .iter()
        .filter_map(|diagnostic| diagnostic.strip_prefix("Ignored file: "))
        .map(str::to_string)
        .collect::<Vec<_>>()
}
pub(crate) fn plan_materialization_payload(
    response: &NativeSyntaxMaterializationResponse,
    mode: &str,
    manifest_path: &Path,
) -> serde_json::Value {
    let rebuilt_paths = response.diff.rebuild_paths();
    let skipped_paths = skipped(response);
    let ignored_paths = ignored(&response.diagnostics);
    let mut payload = serde_json::json!({
            "mode": mode,
            "scanned": response.snapshots.len(),
            "rebuilt": rebuilt_paths.len(),
            "skipped": skipped_paths.len(),
            "ignored": ignored_paths.len(),
            "deleted": response.diff.deleted.len(),
            "diagnostics": response.diagnostics,
            "manifest_path": manifest_path,
            "rebuilt_paths": rebuilt_paths,
            "skipped_paths": skipped_paths.clone(),
            "ignored_paths": ignored_paths,
            "deleted_paths": response.diff.deleted.clone(),
            "would_rebuild": response.diff.rebuild_paths(),
            "would_delete": response.diff.deleted,
            "would_skip": skipped_paths,
    });
    attach_storage(&mut payload, response);
    attach_execution(&mut payload, response);
    payload
}
fn attach_execution(
    payload: &mut serde_json::Value,
    response: &NativeSyntaxMaterializationResponse,
) {
    payload["graph_summary"] = serde_json::json!(response.graph_summary);
    payload["node_rows"] = serde_json::json!(response.node_rows);
    payload["edge_rows"] = serde_json::json!(response.edge_rows);
    payload["connector_rows"] = serde_json::json!(response.connector_rows);
    payload["database_written"] = serde_json::json!(response.database_written);
    payload["progress_events"] = serde_json::json!(response.progress_events);
    payload["phase_timings"] = serde_json::json!(response.phase_timings);
}

fn attach_storage(payload: &mut serde_json::Value, response: &NativeSyntaxMaterializationResponse) {
    if response.storage_format == "syntax-v6" {
        payload["scanned"] =
            serde_json::json!(response.artifacts_reused + response.artifacts_rebuilt);
        payload["storage_format"] = serde_json::json!(response.storage_format);
        payload["active_generation"] = serde_json::json!(response.active_generation);
        payload["cleanup_pending"] = serde_json::json!(response.cleanup_pending);
        payload.as_object_mut().unwrap().remove("manifest_path");
    }
}
