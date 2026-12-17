use super::*;
impl Renderer {
    pub(super) fn append_facets(
        &self,
        pages: &mut Vec<RenderedPage>,
        bundle: &Bundle,
        bundle_index: &BundleIndex,
        context: &RenderContext,
        href: &str,
    ) -> Result<(), RenderError> {
        for concept_type in &bundle_index.types {
            pages.push(self.render_type_page(bundle, bundle_index, concept_type, context, href)?);
        }

        for tag in &bundle_index.tags {
            pages.push(self.render_tag_page(bundle, bundle_index, tag, context, href)?);
        }

        Ok(())
    }
}
