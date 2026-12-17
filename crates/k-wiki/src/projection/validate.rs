use super::*;
impl ProjectionStore {
    pub(super) fn validate_generation(
        &self,
        stage_root: &Path,
        manifest: &ProjectionManifest,
    ) -> Result<(), ProjectionStoreError> {
        let manifest_path = stage_root.join(MANIFEST_FILE);
        if !manifest_path.exists() {
            return Err(ProjectionStoreError::Validation(format!(
                "missing stage manifest at {}",
                manifest_path.display()
            )));
        }

        let diagnostics_bytes = fs::read(stage_root.join(&manifest.diagnostics_path))?;
        if hex_digest(&diagnostics_bytes) != manifest.diagnostics_hash {
            return Err(ProjectionStoreError::Validation(
                "diagnostics hash does not match manifest".into(),
            ));
        }

        for (bundle_id, bundle) in &manifest.bundles {
            check_artifact(stage_root, manifest, bundle_id, bundle)?;
        }

        Ok(())
    }
}
