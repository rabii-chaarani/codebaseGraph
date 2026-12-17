use super::*;
impl Renderer {
    pub(super) fn render_search_page(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex<'_>,
        stylesheet_href: &str,
    ) -> Result<RenderedPage, RenderError> {
        let route = self.routes.search(&bundle.id)?;
        let main = self.search_form(bundle, bundle_index, &route)?;
        let sidebar = render_link_list_panel("Bundle routes", &self.bundle_navigation(bundle)?);

        Ok(self.render_layout(RenderLayout {
            kind: RouteKind::Search,
            route,
            stylesheet_href,
            title: format!("Search {}", bundle.title),
            description: format!("Search index for {}", bundle.title),
            breadcrumbs: vec![
                Breadcrumb::link("Home", &self.routes.home().route),
                Breadcrumb::link(&bundle.title, &self.routes.bundle(&bundle.id)?.route),
                Breadcrumb::current("Search"),
            ],
            page_nav: self.bundle_navigation(bundle)?,
            main,
            sidebar,
            footer: "The search route works as server-rendered navigation even when enhancements are unavailable."
                .to_owned(),
        }))
    }
    pub(super) fn search_form(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex,
        route: &RouteTarget,
    ) -> Result<String, RenderError> {
        Ok(format!(
            "<section class=\"hero\"><p class=\"eyebrow\">Search</p><h1>Search {bundle}</h1><p>Server-rendered concept inventory for keyboard-first browsing.</p></section><section aria-labelledby=\"search-form\"><h2 id=\"search-form\">Search form</h2><form class=\"search-form\" action=\"{action}\" method=\"get\"><label for=\"query\">Query</label><input id=\"query\" name=\"q\" type=\"search\" autocomplete=\"off\" placeholder=\"Search title, id, tags, and headings\"><button type=\"submit\">Search</button></form></section>{list}",
            bundle = escape_html(&bundle.title),
            action = escape_html(&route.route),
            list = render_concept_cards(bundle, &bundle_index.sorted_concepts, &self.routes)?,
        ))
    }
}
