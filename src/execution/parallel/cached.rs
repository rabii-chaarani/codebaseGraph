use super::*;

pub(super) fn load(
    snapshot: &SourceSnapshot,
    artifact_key: &str,
    artifact_store: &ArtifactStore,
) -> Result<Option<PartitionBuildResult>, NativeError> {
    if let Some(partition) = artifact_store.load_partition(
        artifact_key,
        &ArtifactExpectations {
            path: &snapshot.path,
            content_hash: &snapshot.content_hash,
            language: snapshot.language.as_deref().unwrap_or_default(),
        },
    )? {
        let accounted_bytes = partition_accounted_bytes(&partition, snapshot.byte_len);
        return Ok(Some(PartitionBuildResult {
            partition,
            diagnostics: Vec::new(),
            parse_seconds: 0.0,
            graph_build_seconds: 0.0,
            reused_artifact: true,
            transient: None,
            accounted_bytes,
        }));
    }
    Ok(None)
}

pub(super) fn previous(
    previous_entry: Option<&crate::protocol::ManifestEntry>,
    snapshot: &SourceSnapshot,
    artifact_key: &str,
    artifact_store: &ArtifactStore,
) -> Result<Option<PartitionBuildResult>, NativeError> {
    if previous_entry.and_then(|entry| entry.artifact_key.as_deref()) != Some(artifact_key) {
        return Ok(None);
    }
    load(snapshot, artifact_key, artifact_store)
}
