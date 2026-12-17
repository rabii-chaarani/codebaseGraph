use super::*;
impl RouteHelper {
    pub fn search(&self, bundle_id: &str) -> Result<RouteTarget, RenderError> {
        Ok(self.page(&["b", &encode_segment(bundle_id)?, "search"]))
    }

    pub fn graph(&self, bundle_id: &str) -> Result<RouteTarget, RenderError> {
        Ok(self.page(&["b", &encode_segment(bundle_id)?, "graph"]))
    }

    pub fn changes(&self, bundle_id: &str) -> Result<RouteTarget, RenderError> {
        Ok(self.page(&["b", &encode_segment(bundle_id)?, "changes"]))
    }

    pub fn diagnostics(
        &self,
        bundle_id: &str,
        anchor: Option<&str>,
    ) -> Result<RouteTarget, RenderError> {
        Ok(self.page_with_fragment(&["b", &encode_segment(bundle_id)?, "diagnostics"], anchor))
    }
}
