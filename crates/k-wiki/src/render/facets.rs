use super::*;
impl RouteHelper {
    pub fn type_facet(&self, bundle_id: &str, facet: &str) -> Result<RouteTarget, RenderError> {
        Ok(self.page(&[
            "b",
            &encode_segment(bundle_id)?,
            "type",
            &encode_segment(facet)?,
        ]))
    }

    pub fn tag_facet(&self, bundle_id: &str, facet: &str) -> Result<RouteTarget, RenderError> {
        Ok(self.page(&[
            "b",
            &encode_segment(bundle_id)?,
            "tag",
            &encode_segment(facet)?,
        ]))
    }
}
