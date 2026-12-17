use super::*;
impl Renderer {
    pub(super) fn append_content(
        &self,
        pages: &mut Vec<RenderedPage>,
        bundle: &Bundle,
        bundle_index: &BundleIndex,
        context: &RenderContext,
        href: &str,
    ) -> Result<(), RenderError> {
        for directory in bundle
            .directories
            .iter()
            .filter(|directory| !directory.path.is_empty())
        {
            pages.push(self.render_directory_page(
                bundle,
                bundle_index,
                directory,
                context,
                href,
            )?);
        }

        for concept in &bundle.concepts {
            pages.push(self.render_concept_page(bundle, bundle_index, concept, context, href)?);
        }

        Ok(())
    }
}
