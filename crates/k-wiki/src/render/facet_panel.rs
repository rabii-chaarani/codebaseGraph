use super::*;
impl Renderer {
    pub(super) fn render_facet_panel(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex<'_>,
        facet_kind: FacetKind,
    ) -> Result<String, RenderError> {
        let mut items = Vec::new();
        match facet_kind {
            FacetKind::Type => {
                for value in &bundle_index.types {
                    items.push(LinkItem::new(
                        *value,
                        &self.routes.type_facet(&bundle.id, value)?.route,
                    ));
                }
                Ok(render_link_list_panel("Types", &items))
            }
            FacetKind::Tag => {
                for value in &bundle_index.tags {
                    items.push(LinkItem::new(
                        *value,
                        &self.routes.tag_facet(&bundle.id, value)?.route,
                    ));
                }
                Ok(render_link_list_panel("Tags", &items))
            }
        }
    }
}
