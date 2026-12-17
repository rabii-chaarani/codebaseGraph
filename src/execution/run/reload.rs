use super::*;

pub(super) fn load(
    scan: &scan::SourceScan,
    path: &str,
    plan: &planned::Planned,
    store: &ArtifactStore,
    transient: Option<&crate::artifact_store::TransientPartition>,
) -> Result<GraphPartition, NativeError> {
    let Some(transient) = transient else {
        return load_planned_partition(&scan.supported, path, &plan.entries, store);
    };
    let snapshot = &scan.supported[path];
    transient.load(&ArtifactExpectations {
        path,
        content_hash: &snapshot.content_hash,
        language: snapshot.language.as_deref().unwrap_or_default(),
    })
}
