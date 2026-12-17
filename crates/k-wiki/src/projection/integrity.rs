use super::*;
pub(super) fn check_artifact(
    stage_root: &Path,
    manifest: &ProjectionManifest,
    bundle_id: &str,
    bundle: &PublishedBundleArtifact,
) -> Result<(), ProjectionStoreError> {
    let projection_bytes = fs::read(stage_root.join(&bundle.projection_path))?;
    let search_bytes = match &bundle.search_path {
        Some(path) => Some(fs::read(stage_root.join(path))?),
        None => None,
    };

    let content_hash = stable_bundle_hash(
        &projection_bytes,
        search_bytes.as_deref(),
        manifest.dependency_edges.get(bundle_id).ok_or_else(|| {
            ProjectionStoreError::Validation(format!(
                "missing dependency edges for bundle {bundle_id}"
            ))
        })?,
    )?;
    verify_hash("content", bundle_id, &content_hash, &bundle.content_hash)?;
    let output_hash = stable_output_hash(&projection_bytes, search_bytes.as_deref());
    verify_hash("output", bundle_id, &output_hash, &bundle.output_hash)
}
pub(super) fn verify_hash(
    kind: &str,
    bundle_id: &str,
    actual: &str,
    expected: &str,
) -> Result<(), ProjectionStoreError> {
    if actual != expected {
        return Err(ProjectionStoreError::Validation(format!(
            "{kind} hash mismatch for bundle {bundle_id}"
        )));
    }
    Ok(())
}
