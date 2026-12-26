use super::*;
impl LocalWikiService {
    pub(super) fn validate_bundle(&self, request: &ValidateBundleRequest) -> OperationResult {
        let bundle_root = self.configured_bundle_root(&request.bundle_root)?;
        let mut projection = self.compile(&[bundle_root], "runtime", None)?;
        let diagnostics = projection.bundles.remove(0).diagnostics;
        Ok(WikiOperationResponse::Validation(ValidationResponse {
            accepted: accepts_diagnostics(validation_profile(request.profile), &diagnostics),
            diagnostics,
        }))
    }
    pub(super) fn check_links(&self, request: &CheckLinksRequest) -> OperationResult {
        let bundle_root = self.configured_bundle_root(&request.bundle_root)?;
        let mut projection = self.compile(&[bundle_root], "runtime", None)?;
        Ok(WikiOperationResponse::Diagnostics(
            projection.bundles.remove(0).diagnostics,
        ))
    }
}
