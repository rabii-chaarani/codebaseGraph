use super::*;
pub(super) fn new_manifest(context: &StageWriteContext) -> ProjectionManifest {
    ProjectionManifest {
        schema_version: WIKI_SCHEMA_VERSION,
        generation: context.generation_pointer.clone(),
        last_successful_generation: context.generation_pointer.clone(),
        generated_at: context.request.generated_at.clone(),
        okf_version: context.request.okf_version.clone(),
        source_revision: context.request.source_revision.clone(),
        build_duration_ms: context.request.build_duration_ms,
        bundle_roots: BTreeMap::new(),
        bundles: BTreeMap::new(),
        dependency_edges: BTreeMap::new(),
        content_hashes: BTreeMap::new(),
        output_hashes: BTreeMap::new(),
        diagnostics_path: DIAGNOSTICS_FILE.into(),
        diagnostics_hash: context.diagnostics_hash.clone(),
    }
}
pub(super) fn record(
    manifest: &mut ProjectionManifest,
    prepared: &PreparedBundle,
    artifact: PublishedBundleArtifact,
) {
    manifest
        .bundle_roots
        .insert(prepared.bundle_id.clone(), prepared.root_path.clone());
    manifest.dependency_edges.insert(
        prepared.bundle_id.clone(),
        prepared.dependency_index.clone(),
    );
    manifest
        .content_hashes
        .insert(prepared.bundle_id.clone(), prepared.content_hash.clone());
    manifest
        .output_hashes
        .insert(prepared.bundle_id.clone(), prepared.output_hash.clone());
    manifest
        .bundles
        .insert(prepared.bundle_id.clone(), artifact);
}
pub(super) fn artifact_for(prepared: &PreparedBundle) -> PublishedBundleArtifact {
    let projection_path = format!("{PROJECTIONS_DIR}/{}.json", prepared.bundle_id);
    let search_path = prepared
        .search_bytes
        .as_ref()
        .map(|_| format!("{SEARCH_DIR}/{}.idx", prepared.bundle_id));
    PublishedBundleArtifact {
        bundle_id: prepared.bundle_id.clone(),
        root_path: prepared.root_path.clone(),
        source_revision: prepared.source_revision.clone(),
        projection_path,
        search_path,
        content_hash: prepared.content_hash.clone(),
        output_hash: prepared.output_hash.clone(),
    }
}
