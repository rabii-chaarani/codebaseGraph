use super::*;
impl LocalWikiService {
    pub(super) fn build_projection(&self, request: &BuildProjectionRequest) -> OperationResult {
        let roots = self.build_roots(request);
        let mut current = self
            .projection
            .lock()
            .map_err(|_| WikiApiError::new("build_in_progress", "wiki state is unavailable"))?;
        let loaded = Self::load(roots)?;
        let projection = Self::compile_loaded(
            &loaded,
            &request.generated_at,
            request.source_revision.clone(),
        );
        let cache_hit = current
            .as_ref()
            .is_some_and(|cached| cached.sources == loaded && cached.projection == projection);
        if self.cacheable(&loaded) {
            *current = Some(CachedProjection {
                sources: loaded,
                projection: projection.clone(),
            });
        }
        Ok(WikiOperationResponse::ProjectionBuilt(
            ProjectionBuiltResponse {
                projection,
                cache_hit,
            },
        ))
    }
    fn build_roots<'a>(&'a self, request: &'a BuildProjectionRequest) -> &'a [PathBuf] {
        if request.bundle_roots.is_empty() {
            &self.bundle_roots
        } else {
            &request.bundle_roots
        }
    }
    fn cacheable(&self, loaded: &[LoadedBundle]) -> bool {
        let mut configured_roots = self
            .bundle_roots
            .iter()
            .map(|root| root.canonicalize())
            .collect::<Result<Vec<_>, _>>()
            .unwrap_or_default();
        configured_roots.sort();
        let mut loaded_roots = loaded
            .iter()
            .map(|bundle| bundle.root_path.clone())
            .collect::<Vec<_>>();
        loaded_roots.sort();
        // Permissive builds may expose partial content and diagnostics,
        // but must not replace the configured service's last good cache.
        configured_roots == loaded_roots && Self::ensure_acquired(loaded).is_ok()
    }
}
