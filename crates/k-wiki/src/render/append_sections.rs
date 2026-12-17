use super::*;
impl Renderer {
    pub(super) fn append_sections(
        &self,
        pages: &mut Vec<RenderedPage>,
        bundle: &Bundle,
        bundle_index: &BundleIndex,
        context: &RenderContext,
        href: &str,
    ) -> Result<(), RenderError> {
        pages.push(self.render_search_page(bundle, bundle_index, href)?);
        pages.push(self.render_graph_page(bundle, bundle_index, context, href)?);
        pages.push(self.render_changes_page(bundle, bundle_index, href)?);
        pages.push(self.render_diagnostics_page(bundle, bundle_index, href)?);
        Ok(())
    }
}
