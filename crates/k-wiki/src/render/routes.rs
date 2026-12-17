use super::*;
impl RouteHelper {
    pub fn new(base_path: impl AsRef<str>) -> Result<Self, RenderError> {
        let mut base_segments = Vec::new();
        for segment in base_path.as_ref().split('/') {
            if segment.is_empty() {
                continue;
            }
            base_segments.push(encode_segment(segment)?);
        }
        Ok(Self { base_segments })
    }

    pub fn decode_segment(segment: &str) -> Result<String, RenderError> {
        decode_segment(segment)
    }

    pub fn home(&self) -> RouteTarget {
        self.page(&[])
    }

    pub fn bundle(&self, bundle_id: &str) -> Result<RouteTarget, RenderError> {
        Ok(self.page(&["b", &encode_segment(bundle_id)?]))
    }

    pub fn directory(
        &self,
        bundle_id: &str,
        directory_path: &str,
    ) -> Result<RouteTarget, RenderError> {
        let mut segments = vec!["b".to_owned(), encode_segment(bundle_id)?, "d".to_owned()];
        segments.extend(encode_path_segments(directory_path)?);
        Ok(self.page_owned(segments))
    }
}
