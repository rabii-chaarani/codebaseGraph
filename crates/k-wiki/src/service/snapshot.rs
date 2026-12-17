use super::*;
impl LocalWikiService {
    pub(super) fn projection(&self) -> Result<WikiProjection, WikiApiError> {
        let mut guard = self
            .projection
            .lock()
            .map_err(|_| WikiApiError::new("build_in_progress", "wiki state is unavailable"))?;
        // Loading under the publication lock prevents an older request from
        // replacing a newer snapshot. Compare content, not filesystem clocks.
        let loaded = self.load_configured()?;
        Self::ensure_acquired(&loaded)?;
        if let Some(cached) = guard.as_ref() {
            if cached.sources == loaded {
                return Ok(cached.projection.clone());
            }
        }
        let projection = Self::compile_loaded(&loaded, "runtime", None);
        *guard = Some(CachedProjection {
            sources: loaded,
            projection: projection.clone(),
        });
        Ok(projection)
    }
}
