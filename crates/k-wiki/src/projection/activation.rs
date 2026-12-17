use super::*;
impl ProjectionStore {
    pub(super) fn activate(
        &self,
        request: &PublishRequest,
        manifest: &ProjectionManifest,
    ) -> Result<(), ProjectionStoreError> {
        if let Some(FailurePoint::BeforePointerSwap) = request.inject_failure {
            return Err(ProjectionStoreError::FailureInjected(
                FailurePoint::BeforePointerSwap,
            ));
        }

        let latest = self.latest_issued();
        if request.token.sequence < latest {
            let generation_root = self
                .state_root()
                .join(GENERATIONS_DIR)
                .join(&request.token.generation_id);
            let _ = fs::remove_dir_all(&generation_root);
            return Err(ProjectionStoreError::StaleGeneration {
                attempted: request.token.sequence,
                latest,
            });
        }
        self.publish_pointer(manifest, request.token.sequence)
    }
    fn publish_pointer(
        &self,
        manifest: &ProjectionManifest,
        sequence: u64,
    ) -> Result<(), ProjectionStoreError> {
        write_json_atomically(self.state_root().join(MANIFEST_FILE), manifest)?;
        write_json_atomically(self.state_root().join(CURRENT_FILE), &manifest.generation)?;
        self.write_cache_entries(manifest)?;

        let mut runtime = self
            .runtime
            .lock()
            .expect("projection runtime mutex poisoned");
        runtime.latest_published_sequence = sequence;
        drop(runtime);
        Ok(())
    }
    fn latest_issued(&self) -> u64 {
        let runtime = self
            .runtime
            .lock()
            .expect("projection runtime mutex poisoned");
        runtime.latest_issued_sequence
    }
}
