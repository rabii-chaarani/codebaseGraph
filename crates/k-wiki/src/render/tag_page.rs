use super::*;
impl Renderer {
    pub(super) fn render_tag_page(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex<'_>,
        tag: &str,
        context: &RenderContext,
        stylesheet_href: &str,
    ) -> Result<RenderedPage, RenderError> {
        let route = self.routes.tag_facet(&bundle.id, tag)?;
        let main = self.tag_listing(bundle, bundle_index, tag)?;
        let sidebar = self.directory_sidebar(bundle, context)?;
        Ok(self.render_layout(RenderLayout {
            kind: RouteKind::TagFacet,
            route,
            stylesheet_href,
            title: format!("Tag: {}", tag),
            description: format!("Browse #{} concepts in {}", tag, bundle.title),
            breadcrumbs: vec![
                Breadcrumb::link("Home", &self.routes.home().route),
                Breadcrumb::link(&bundle.title, &self.routes.bundle(&bundle.id)?.route),
                Breadcrumb::current(tag),
            ],
            page_nav: self.bundle_navigation(bundle)?,
            main,
            sidebar,
            footer: "Tag routes stay reversible through centralized segment encoding.".to_owned(),
        }))
    }
    pub(super) fn tag_listing(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex,
        tag: &str,
    ) -> Result<String, RenderError> {
        let concepts = bundle_index
            .concepts_by_tag
            .get(tag)
            .cloned()
            .unwrap_or_default();
        Ok(format!(
            "<section class=\"hero\"><p class=\"eyebrow\">Tag</p><h1>{title}</h1><p>{count} concepts tagged with this keyword.</p></section>{list}",
            title = escape_html(tag),
            count = concepts.len(),
            list = render_concept_cards(bundle, &concepts, &self.routes)?,
        ))
    }
}
