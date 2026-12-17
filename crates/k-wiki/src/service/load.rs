use super::*;
impl LocalWikiService {
    pub(super) fn compile(
        &self,
        roots: &[PathBuf],
        generated_at: &str,
        source_revision: Option<String>,
    ) -> Result<WikiProjection, WikiApiError> {
        let loaded = Self::load(roots)?;
        Ok(Self::compile_loaded(&loaded, generated_at, source_revision))
    }

    pub(super) fn load(roots: &[PathBuf]) -> Result<Vec<LoadedBundle>, WikiApiError> {
        discover_bundles(roots)
            .map_err(|_| WikiApiError::new("bundle_not_found", "bundle could not be loaded"))
    }

    pub(super) fn load_configured(&self) -> Result<Vec<LoadedBundle>, WikiApiError> {
        // Losing access to a configured root is an acquisition failure,
        // rather than a caller requesting an unknown bundle.
        discover_bundles(&self.bundle_roots).map_err(|_| {
            WikiApiError::new(
                "source_unavailable",
                "configured wiki source could not be loaded",
            )
        })
    }
}
