use super::*;
impl ProjectionStore {
    pub(super) fn write_stage(
        &self,
        stage_root: &Path,
        context: StageWriteContext<'_>,
    ) -> Result<ProjectionManifest, ProjectionStoreError> {
        let mut manifest = new_manifest(&context);
        for prepared in context.prepared_bundles {
            let artifact = artifact_for(prepared);
            self.stage_artifact(stage_root, context.current_manifest, prepared, &artifact)?;
            record(&mut manifest, prepared, artifact);
        }
        fs::write(stage_root.join(DIAGNOSTICS_FILE), context.diagnostics_bytes)?;
        fs::write(
            stage_root.join(MANIFEST_FILE),
            stable_json_bytes(&manifest)?,
        )?;
        Ok(manifest)
    }
}
