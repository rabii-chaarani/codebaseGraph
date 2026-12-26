use super::*;
impl LocalWikiService {
    pub(super) fn configured_bundle_root(
        &self,
        requested: &std::path::Path,
    ) -> Result<PathBuf, WikiApiError> {
        let requested = requested
            .canonicalize()
            .map_err(|_| WikiApiError::new("bundle_not_found", "bundle could not be loaded"))?;
        self.bundle_roots
            .iter()
            .filter_map(|root| root.canonicalize().ok())
            .find(|root| *root == requested)
            .ok_or_else(|| {
                WikiApiError::new("bundle_not_found", "bundle is not configured for this wiki")
            })
    }

    pub(super) fn bundle_root_for_id(&self, bundle_id: &str) -> Result<PathBuf, WikiApiError> {
        self.bundle_roots
            .iter()
            .filter_map(|root| root.canonicalize().ok())
            .find(|root| root.file_name().and_then(|name| name.to_str()) == Some(bundle_id))
            .ok_or_else(|| WikiApiError::new("bundle_not_found", "bundle was not found"))
    }
}
