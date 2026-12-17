use super::*;
impl RouteHelper {
    pub(super) fn page(&self, segments: &[&str]) -> RouteTarget {
        let owned = segments
            .iter()
            .map(|segment| (*segment).to_owned())
            .collect();
        self.page_owned(owned)
    }

    pub(super) fn page_with_fragment(
        &self,
        segments: &[&str],
        fragment: Option<&str>,
    ) -> RouteTarget {
        let owned = segments
            .iter()
            .map(|segment| (*segment).to_owned())
            .collect();
        self.page_owned_with_fragment(owned, fragment)
    }

    pub(super) fn page_owned(&self, segments: Vec<String>) -> RouteTarget {
        self.page_owned_with_fragment(segments, None)
    }

    pub(super) fn page_owned_with_fragment(
        &self,
        segments: Vec<String>,
        fragment: Option<&str>,
    ) -> RouteTarget {
        let mut route_segments = self.base_segments.clone();
        route_segments.extend(segments.iter().cloned());

        let mut route = String::from("/");
        if !route_segments.is_empty() {
            route.push_str(&route_segments.join("/"));
            route.push('/');
        }
        if let Some(fragment) = fragment {
            route.push('#');
            route.push_str(&escape_fragment_identifier(fragment));
        }

        let mut output_path = PathBuf::new();
        for segment in route_segments {
            output_path.push(segment);
        }
        output_path.push("index.html");

        RouteTarget { route, output_path }
    }
}
