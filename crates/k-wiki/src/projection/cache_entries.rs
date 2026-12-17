use super::*;
impl ProjectionStore {
    pub(super) fn write_cache_entries(
        &self,
        manifest: &ProjectionManifest,
    ) -> Result<(), ProjectionStoreError> {
        for bundle in manifest.bundles.values() {
            let entry = BundleCacheEntry {
                schema_version: manifest.schema_version,
                bundle_id: bundle.bundle_id.clone(),
                generation_id: manifest.generation.generation_id.clone(),
                content_hash: bundle.content_hash.clone(),
                output_hash: bundle.output_hash.clone(),
                projection_path: bundle.projection_path.clone(),
                search_path: bundle.search_path.clone(),
            };
            write_json_atomically(
                self.state_root()
                    .join(CACHE_DIR)
                    .join(format!("{}.json", bundle.content_hash)),
                &entry,
            )?;
        }
        Ok(())
    }
}
