use super::*;
pub(super) fn load_planned_partition(
    supported: &BTreeMap<String, crate::protocol::SourceSnapshot>,
    path: &str,
    planned_entries: &BTreeMap<String, ManifestEntry>,
    artifact_store: &ArtifactStore,
) -> Result<GraphPartition, NativeError> {
    let snapshot = supported.get(path).ok_or_else(|| {
        NativeError::InvalidInput(format!(
            "missing scanned source metadata after execution planning: {path}"
        ))
    })?;

    let artifact_key = planned_key(planned_entries, path)?;
    artifact_store
        .load_partition(
            artifact_key,
            &ArtifactExpectations {
                path,
                content_hash: &snapshot.content_hash,
                language: snapshot.language.as_deref().unwrap_or_default(),
            },
        )?
        .ok_or_else(|| {
            NativeError::InvalidInput(format!(
                "persisted artifact could not be reloaded after execution planning: {path}"
            ))
        })
}

pub(super) fn planned_key<'a>(
    planned_entries: &'a BTreeMap<String, ManifestEntry>,
    path: &str,
) -> Result<&'a str, NativeError> {
    let planned_entry = planned_entries.get(path).ok_or_else(|| {
        NativeError::InvalidInput(format!(
            "missing planned manifest entry after artifact persistence: {path}"
        ))
    })?;
    let artifact_key = planned_entry.artifact_key.as_deref().ok_or_else(|| {
        NativeError::InvalidInput(format!(
            "missing artifact key after execution planning: {path}"
        ))
    })?;
    Ok(artifact_key)
}
