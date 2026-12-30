use super::*;
pub(super) fn reconcile_completed_publication(
    options: &MaterializeOptions,
    before: Option<String>,
    build_id: &str,
) -> Result<NativeSyntaxMaterializationResponse, String> {
    let runtime = published_runtime(options, before)?;
    if crate::api::syntax_v6() {
        return syntax_result(&runtime, build_id);
    }
    legacy_result(runtime, build_id)
}
fn legacy_result(
    runtime: RepoRuntime,
    build_id: &str,
) -> Result<NativeSyntaxMaterializationResponse, String> {
    let manifest = read_manifest(&runtime.manifest_path)?;
    let graph_summary = GraphSummary {
        node_count: manifest.files.values().map(|entry| entry.node_count).sum(),
        edge_count: manifest.files.values().map(|entry| entry.edge_count).sum(),
    };

    let mut response = recovered(build_id, manifest.files.keys().cloned().collect());
    response.skipped = false;
    response.database_written = true;
    response.storage_format = if runtime.storage_root.is_some() {
        "managed_v2".to_string()
    } else {
        "direct".to_string()
    };
    response.active_generation = runtime
        .active_read
        .as_ref()
        .map(|read| read.generation_id.clone());
    response.graph_summary = graph_summary;
    response.search_backend = manifest.search_backend;
    Ok(response)
}

fn recovered(build_id: &str, unchanged: Vec<String>) -> NativeSyntaxMaterializationResponse {
    NativeSyntaxMaterializationResponse::skipped(
        BTreeMap::new(),
        ManifestDiff {
            added: Vec::new(),
            modified: Vec::new(),
            unchanged,
            deleted: Vec::new(),
            force_rebuild: false,
        },
        vec![format!(
            "reconciled completed materialization worker build {build_id} after result loss"
        )],
        Vec::new(),
        BTreeMap::new(),
    )
}
fn published_runtime(
    options: &MaterializeOptions,
    before: Option<String>,
) -> Result<RepoRuntime, String> {
    let runtime = reconcile_runtime(options)?;
    let after = publication_marker_from_runtime(&runtime)?;
    if before == after {
        return Err(
            "materialization worker exited successfully without a result or publication".into(),
        );
    }
    Ok(runtime)
}

#[cfg(test)]
#[test]
fn lost_result_requires_changed_syntax_publication() {
    let root = crate::test_paths::unique_temp_dir("syntax-worker-loss");
    fs::create_dir(&root).unwrap();
    let runtime = resolve_runtime(&RepoSelector {
        repo_root: Some(root),
        ..Default::default()
    })
    .unwrap();
    let options = MaterializeOptions::for_runtime(&runtime);
    let before = publication_marker(&options).unwrap();
    let (_, built) = execute_materialization(&options).unwrap();
    let recovered = reconcile_completed_publication(&options, before, "test").unwrap();
    assert_eq!(recovered.storage_format, "syntax-v6");
    assert_eq!(recovered.active_generation, built.active_generation);
    let current = publication_marker(&options).unwrap();
    assert!(reconcile_completed_publication(&options, current, "test").is_err());
}

fn syntax_result(
    runtime: &RepoRuntime,
    build_id: &str,
) -> Result<NativeSyntaxMaterializationResponse, String> {
    let dir = crate::api::syntax::checked_store(&runtime.repo_root).map_err(|e| e.message)?;
    let snapshot = crate::api::SyntaxSnapshot::open(&dir).map_err(|e| e.to_string())?;
    snapshot.verify_receipts().map_err(|e| e.to_string())?;
    let mut response = recovered(build_id, snapshot.paths().map(str::to_owned).collect());
    response.skipped = false;
    response.storage_format = "syntax-v6".into();
    response.active_generation = Some(crate::hash::hex_lower(&snapshot.generation()));
    response.cleanup_pending = true;
    Ok(response)
}
