use super::*;
impl RouteHelper {
    pub fn asset(&self, relative_path: &str) -> Result<RouteTarget, RenderError> {
        let mut segments = Vec::new();
        for segment in relative_path.split('/') {
            if segment.is_empty() {
                continue;
            }
            segments.push(encode_segment(segment)?);
        }
        Ok(self.asset_owned(segments))
    }
}
