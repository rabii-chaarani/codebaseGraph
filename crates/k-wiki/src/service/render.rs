use super::*;
impl LocalWikiService {
    pub(super) fn render_projection(
        &self,
        projection: WikiProjection,
        output_root: &std::path::Path,
        base_url: &str,
    ) -> Result<WikiOperationResponse, WikiApiError> {
        let renderer = Renderer::new(RenderOptions {
            base_path: base_url.to_string(),
        })
        .map_err(|_| WikiApiError::new("render_failed", "site could not be rendered"))?;
        let site = renderer
            .render_site(&projection, &RenderContext::default())
            .map_err(|_| WikiApiError::new("render_failed", "site could not be rendered"))?;
        site.write_to(output_root)
            .map_err(|_| WikiApiError::new("render_failed", "site could not be written"))?;
        Ok(WikiOperationResponse::SiteRendered(SiteRenderedResponse {
            route_count: site.pages.len(),
            asset_count: site.assets.len(),
        }))
    }
}
