use super::*;
impl ProjectionStore {
    pub(super) fn copy_artifact(
        &self,
        root: &Path,
        generation: &GenerationPointer,
        existing: &PublishedBundleArtifact,
        target: &PublishedBundleArtifact,
    ) -> Result<(), ProjectionStoreError> {
        copy_if_needed(
            self.absolute_generation_artifact_path(&existing.projection_path, generation),
            root.join(&target.projection_path),
        )?;
        if let Some(source) = &existing.search_path {
            let path = target
                .search_path
                .as_deref()
                .expect("search path should exist when reusing search artifact");
            copy_if_needed(
                self.absolute_generation_artifact_path(source, generation),
                root.join(path),
            )?;
        }
        Ok(())
    }
    pub(super) fn absolute_generation_artifact_path(
        &self,
        relative_path: &str,
        generation: &GenerationPointer,
    ) -> PathBuf {
        self.state_root()
            .join(GENERATIONS_DIR)
            .join(&generation.generation_id)
            .join(relative_path)
    }
}
