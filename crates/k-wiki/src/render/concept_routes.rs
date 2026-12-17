use super::*;
impl RouteHelper {
    pub fn concept(
        &self,
        bundle_id: &str,
        concept_id: &str,
        fragment: Option<&str>,
    ) -> Result<RouteTarget, RenderError> {
        let mut segments = vec!["b".to_owned(), encode_segment(bundle_id)?, "c".to_owned()];
        segments.extend(encode_path_segments(concept_id)?);
        Ok(self.page_owned_with_fragment(segments, fragment))
    }

    pub fn concept_source_directory(
        &self,
        bundle_id: &str,
        concept_id: &str,
    ) -> Result<RouteTarget, RenderError> {
        let directory_path = concept_parent_path(concept_id);
        if directory_path.is_empty() {
            self.bundle(bundle_id)
        } else {
            self.directory(bundle_id, &directory_path)
        }
    }
}
