use super::*;
pub(super) fn validate(artifact_root: &Path, manifest: &NativeManifest) -> Result<(), String> {
    let artifact_store = ArtifactStore::new(artifact_root);
    let artifact_keys = artifact_store
        .list_keys()
        .map_err(|error| {
            format!(
                "failed to list artifacts in {}: {error}",
                artifact_root.display()
            )
        })?
        .into_iter()
        .collect::<BTreeSet<_>>();
    for (path, entry) in &manifest.files {
        let artifact_key = entry
            .artifact_key
            .as_deref()
            .ok_or_else(|| format!("manifest entry {path} is missing an artifact_key"))?;
        if artifact_key.is_empty() {
            return Err(format!("manifest entry {path} has an empty artifact_key"));
        }
        if !artifact_keys.contains(artifact_key) {
            return Err(format!(
                "manifest entry {path} references missing artifact {artifact_key}"
            ));
        }
    }
    Ok(())
}
