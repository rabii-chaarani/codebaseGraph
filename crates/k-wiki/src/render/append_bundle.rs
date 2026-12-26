use super::*;
impl Renderer {
    pub(super) fn append_bundle(
        &self,
        pages: &mut Vec<RenderedPage>,
        bundle: &Bundle,
        context: &RenderContext,
        href: &str,
    ) -> Result<(), RenderError> {
        let bundle_index = BundleIndex::new(bundle)?;
        pages.push(self.render_bundle_page(bundle, &bundle_index, context, href)?);

        self.append_content(pages, bundle, &bundle_index, context, href)?;
        self.append_facets(pages, bundle, &bundle_index, context, href)?;
        self.append_sections(pages, bundle, &bundle_index, context, href)?;
        Ok(())
    }
}
