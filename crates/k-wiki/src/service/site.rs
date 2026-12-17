use super::*;
impl LocalWikiService {
    pub(super) fn build_site(&self, request: &BuildSiteRequest) -> OperationResult {
        let bundle_root = self.configured_bundle_root(&request.bundle_root)?;
        let projection = self.compile(std::slice::from_ref(&bundle_root), "runtime", None)?;
        self.render_projection(projection, &request.output_root, &request.base_url)
    }
    pub(super) fn render_site(&self, request: &RenderSiteRequest) -> OperationResult {
        let mut projection = self.projection()?;
        if !request.bundle_ids.is_empty() {
            projection
                .bundles
                .retain(|bundle| request.bundle_ids.contains(&bundle.id));
            if projection.bundles.is_empty() {
                return Err(WikiApiError::new(
                    "bundle_not_found",
                    "no requested bundle was found",
                ));
            }
            projection.normalize();
        }
        self.render_projection(projection, &request.output_root, &request.base_url)
    }
}
