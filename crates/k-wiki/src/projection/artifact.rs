use super::*;
impl ProjectionStore {
    pub(super) fn stage_artifact(
        &self,
        stage_root: &Path,
        current: Option<&ProjectionManifest>,
        prepared: &PreparedBundle,
        artifact: &PublishedBundleArtifact,
    ) -> Result<(), ProjectionStoreError> {
        if let Some(manifest) = current {
            if let Some(existing) = manifest
                .bundles
                .get(&prepared.bundle_id)
                .filter(|a| a.content_hash == prepared.content_hash)
            {
                return self.copy_artifact(stage_root, &manifest.generation, existing, artifact);
            }
        }
        fs::write(
            stage_root.join(&artifact.projection_path),
            &prepared.projection_bytes,
        )?;
        if let (Some(bytes), Some(path)) = (&prepared.search_bytes, &artifact.search_path) {
            fs::write(stage_root.join(path), bytes)?;
        }
        Ok(())
    }
}
