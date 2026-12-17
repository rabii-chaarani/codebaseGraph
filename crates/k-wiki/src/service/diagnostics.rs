use super::*;
impl LocalWikiService {
    pub(super) fn get_diagnostics(&self, request: &GetDiagnosticsRequest) -> OperationResult {
        let loaded = self
            .load_configured()?
            .into_iter()
            .find(|bundle| bundle.id == request.bundle_id)
            .ok_or_else(|| WikiApiError::new("bundle_not_found", "bundle was not found"))?;
        let mut projection = Self::compile_loaded(&[loaded], "runtime", None);
        Ok(WikiOperationResponse::Diagnostics(
            projection.bundles.remove(0).diagnostics,
        ))
    }
}
