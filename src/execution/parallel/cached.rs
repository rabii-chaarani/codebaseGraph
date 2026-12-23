use super::*;

use crate::artifact_store::Format;
fn load(
    format: Format,
    snapshot: &SourceSnapshot,
    artifact_key: &str,
    artifact_store: &ArtifactStore,
) -> Result<Option<PartitionBuildResult>, NativeError> {
    if let Some(partition) = artifact_store.load_version(
        artifact_key,
        &ArtifactExpectations {
            path: &snapshot.path,
            content_hash: &snapshot.content_hash,
            language: snapshot.language.as_deref().unwrap_or_default(),
        },
        format,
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
    request: &NativeSyntaxMaterializationRequest,
    profile: &LanguageProfile,
    previous_entry: Option<&crate::protocol::ManifestEntry>,
    snapshot: &SourceSnapshot,
    artifact_key: &str,
    artifact_store: &ArtifactStore,
) -> Result<Option<PartitionBuildResult>, NativeError> {
    let Some(key) = previous_entry.and_then(|entry| entry.artifact_key.as_deref()) else {
        return Ok(None);
    };
    if key == artifact_key {
        return load(Format::Current, snapshot, key, artifact_store);
    }
    if key != ArtifactStore::versioned_key(request, snapshot, Some(profile), Format::Legacy as u64)?
    {
        return Ok(None);
    }
    let Some(mut hit) = load(Format::Legacy, snapshot, key, artifact_store)? else {
        return Ok(None);
    };
    hit.partition.set_artifact_key(artifact_key);
    hit.transient = publication::store(artifact_store, request, artifact_key, &hit.partition)?;
    if hit.transient.is_some() {
        hit.diagnostics.push(format!("artifact cache publication conflict for {}; migrated via a per-run copy; canonical cache preserved", snapshot.path));
    }
    Ok(Some(hit))
}
