use super::*;
impl Renderer {
    pub(super) fn render_concept_page(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex<'_>,
        concept: &Concept,
        context: &RenderContext,
        stylesheet_href: &str,
    ) -> Result<RenderedPage, RenderError> {
        let route = self.routes.concept(&bundle.id, &concept.id, None)?;
        let main = self.article(bundle, bundle_index, concept)?;
        let sidebar = self.concept_sidebar(bundle, concept, context)?;
        Ok(self.render_layout(RenderLayout {
            kind: RouteKind::Concept,
            route,
            stylesheet_href,
            title: concept.display_title().to_owned(),
            description: concept
                .description
                .clone()
                .unwrap_or_else(|| format!("Concept page for {}", concept.id)),
            breadcrumbs: self.concept_breadcrumbs(bundle, concept)?,
            page_nav: self.bundle_navigation(bundle)?,
            main,
            sidebar,
            footer: "Concept pages surface backlinks, citations, diagnostics, and related graph context without inline scripts."
                .to_owned(),
        }))
    }

    pub(super) fn concept_sidebar(
        &self,
        bundle: &Bundle,
        concept: &Concept,
        context: &RenderContext,
    ) -> Result<String, RenderError> {
        Ok(format!(
            "{}{}{}",
            render_table_of_contents(&concept.headings),
            render_link_list_panel("Bundle routes", &self.bundle_navigation(bundle)?),
            render_related_context_panel(
                "Related graph context",
                context.concept_items(&bundle.id, &concept.id),
            ),
        ))
    }
}
