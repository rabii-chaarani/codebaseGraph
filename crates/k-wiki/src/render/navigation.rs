use super::*;
impl Renderer {
    pub(super) fn bundle_navigation(&self, bundle: &Bundle) -> Result<Vec<LinkItem>, RenderError> {
        Ok(vec![
            LinkItem::new("Overview", &self.routes.bundle(&bundle.id)?.route),
            LinkItem::new("Search", &self.routes.search(&bundle.id)?.route),
            LinkItem::new("Graph neighborhood", &self.routes.graph(&bundle.id)?.route),
            LinkItem::new("Changes", &self.routes.changes(&bundle.id)?.route),
            LinkItem::new(
                "Diagnostics",
                &self.routes.diagnostics(&bundle.id, None)?.route,
            ),
        ])
    }

    pub(super) fn bundle_top_concepts(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex<'_>,
    ) -> Result<Vec<LinkItem>, RenderError> {
        let mut items = Vec::new();
        for concept in bundle_index.sorted_concepts.iter().take(6) {
            items.push(LinkItem::new(
                concept.display_title(),
                &self.routes.concept(&bundle.id, &concept.id, None)?.route,
            ));
        }
        Ok(items)
    }
}
