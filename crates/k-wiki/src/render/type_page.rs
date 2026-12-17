use super::*;
impl Renderer {
    pub(super) fn render_type_page(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex<'_>,
        concept_type: &str,
        context: &RenderContext,
        stylesheet_href: &str,
    ) -> Result<RenderedPage, RenderError> {
        let route = self.routes.type_facet(&bundle.id, concept_type)?;
        let main = self.type_listing(bundle, bundle_index, concept_type)?;
        let sidebar = self.directory_sidebar(bundle, context)?;
        Ok(self.render_layout(RenderLayout {
            kind: RouteKind::TypeFacet,
            route,
            stylesheet_href,
            title: format!("Type: {}", concept_type),
            description: format!("Browse {} concepts in {}", concept_type, bundle.title),
            breadcrumbs: vec![
                Breadcrumb::link("Home", &self.routes.home().route),
                Breadcrumb::link(&bundle.title, &self.routes.bundle(&bundle.id)?.route),
                Breadcrumb::current(concept_type),
            ],
            page_nav: self.bundle_navigation(bundle)?,
            main,
            sidebar,
            footer: "Facet pages keep deterministic concept ordering and stable routes.".to_owned(),
        }))
    }
    pub(super) fn type_listing(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex,
        concept_type: &str,
    ) -> Result<String, RenderError> {
        let concepts = bundle_index
            .concepts_by_type
            .get(concept_type)
            .cloned()
            .unwrap_or_default();
        Ok(format!(
            "<section class=\"hero\"><p class=\"eyebrow\">Type</p><h1>{title}</h1><p>{count} concepts tagged with this type.</p></section>{list}",
            title = escape_html(concept_type),
            count = concepts.len(),
            list = render_concept_cards(bundle, &concepts, &self.routes)?,
        ))
    }
}
