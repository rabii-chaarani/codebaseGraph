use crate::api::lifecycle::state::GraphStatePaths;
use crate::api::materialization::default_excluded_parts;
use crate::protocol::{NativeSyntaxMaterializationRequest, NativeSyntaxMaterializationResponse};
use serde_json::json;
use std::fs;
use std::path::Path;

pub(super) fn existing_graph_materialization_payload(
    mode: &str,
    paths: &GraphStatePaths,
) -> serde_json::Value {
    json!({
        "mode": mode,
        "database_path": paths.db_path,
        "manifest_path": paths.manifest_path,
        "database_written": false,
        "skipped": true,
        "skip_reason": "existing_graph_state",
        "rebuilt": 0,
        "deleted": 0,
        "node_rows": 0,
        "edge_rows": 0,
        "connector_rows": 0,
        "diagnostics": [],
        "phase_timings": {},
    })
}

mod report;
pub(super) use report::materialization_payload;
mod scan;
use scan::scan_source_snapshots;
pub(super) fn dry_run_materialization_payload(
    request: &NativeSyntaxMaterializationRequest,
    paths: &GraphStatePaths,
) -> serde_json::Value {
    let snapshots = scan_source_snapshots(Path::new(&request.source_root));
    let scanned = snapshots.len();
    let skipped_paths = snapshots
        .into_iter()
        .filter_map(|(path, language)| if language.is_none() { Some(path) } else { None })
        .collect::<Vec<_>>();
    json!({
        "mode": "dry_run",
        "scanned": scanned,
        "rebuilt": 0,
        "skipped": skipped_paths.len(),
        "deleted": 0,
        "diagnostics": [],
        "manifest_path": paths.manifest_path,
        "rebuilt_paths": [],
        "skipped_paths": skipped_paths,
        "deleted_paths": [],
        "graph_summary": {},
    })
}

mod language;
pub(super) use language::language_for_path;
#[cfg(test)]
#[test]
fn setup_reports_ignored_paths() {
    let paths = GraphStatePaths::derive(Path::new("example"));
    let r = NativeSyntaxMaterializationResponse {
        diagnostics: vec!["Ignored file: a".into()],
        ..Default::default()
    };
    let value = report::materialization_payload(&r, "full", &paths);
    assert_eq!(value["ignored_paths"], json!(["a"]));
    assert_eq!(value["manifest_path"], json!(paths.manifest_path));
}
