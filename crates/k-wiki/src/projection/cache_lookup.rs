use super::*;
impl ProjectionStore {
    pub fn is_cache_hit(
        &self,
        bundle_id: &str,
        content_hash: &str,
    ) -> Result<bool, ProjectionStoreError> {
        let cache_path = self
            .state_root()
            .join(CACHE_DIR)
            .join(format!("{content_hash}.json"));
        let Some(entry): Option<BundleCacheEntry> = read_json_if_exists(cache_path)? else {
            return Ok(false);
        };

        if entry.bundle_id != bundle_id {
            return Ok(false);
        }

        Ok(self.artifacts_present(&entry))
    }
    fn artifacts_present(&self, entry: &BundleCacheEntry) -> bool {
        let generation_root = self
            .state_root()
            .join(GENERATIONS_DIR)
            .join(&entry.generation_id);

        let projection_exists = generation_root.join(&entry.projection_path).exists();
        let search_exists = entry
            .search_path
            .as_deref()
            .map(|path| generation_root.join(path).exists())
            .unwrap_or(true);

        projection_exists && search_exists
    }
}
