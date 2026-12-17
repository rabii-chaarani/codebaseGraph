use super::*;
impl RouteHelper {
    pub(super) fn asset_owned(&self, segments: Vec<String>) -> RouteTarget {
        let mut route_segments = self.base_segments.clone();
        route_segments.extend(segments.iter().cloned());

        let route = if route_segments.is_empty() {
            "/".to_owned()
        } else {
            format!("/{}", route_segments.join("/"))
        };

        let mut output_path = PathBuf::new();
        for segment in route_segments {
            output_path.push(segment);
        }

        RouteTarget { route, output_path }
    }
}
