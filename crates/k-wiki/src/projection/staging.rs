use super::*;
impl ProjectionStore {
    pub(super) fn stage_generation(
        &self,
        context: StageWriteContext,
    ) -> Result<ProjectionManifest, ProjectionStoreError> {
        let request = context.request;
        let stage_root = self.prepare_stage(request)?;
        let manifest = self.write_stage(&stage_root, context)?;

        if let Some(FailurePoint::AfterStageWrite) = request.inject_failure {
            let _ = fs::remove_dir_all(&stage_root);
            return Err(ProjectionStoreError::FailureInjected(
                FailurePoint::AfterStageWrite,
            ));
        }

        self.validate_generation(&stage_root, &manifest)?;

        let generation_root = self
            .state_root()
            .join(GENERATIONS_DIR)
            .join(&request.token.generation_id);
        fs::rename(&stage_root, &generation_root)?;
        Ok(manifest)
    }
    fn prepare_stage(&self, request: &PublishRequest) -> Result<PathBuf, ProjectionStoreError> {
        let stage_root = self
            .state_root()
            .join(STAGING_DIR)
            .join(&request.token.generation_id);
        fs::create_dir_all(stage_root.join(PROJECTIONS_DIR))?;
        fs::create_dir_all(stage_root.join(SEARCH_DIR))?;
        fs::create_dir_all(stage_root.join(SITE_DIR))?;

        Ok(stage_root)
    }
}
