use super::*;
impl Renderer {
    pub(super) fn render_graph_page(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex<'_>,
        context: &RenderContext,
        stylesheet_href: &str,
    ) -> Result<RenderedPage, RenderError> {
        let route = self.routes.graph(&bundle.id)?;
        let main = self.graph_body(bundle, bundle_index, context)?;
        let sidebar = self.graph_sidebar(bundle, context)?;
        Ok(self.render_layout(RenderLayout {
            kind: RouteKind::Graph,
            route,
            stylesheet_href,
            title: format!("Graph neighborhood for {}", bundle.title),
            description: format!("Optional graph context for {}", bundle.title),
            breadcrumbs: vec![
                Breadcrumb::link("Home", &self.routes.home().route),
                Breadcrumb::link(&bundle.title, &self.routes.bundle(&bundle.id)?.route),
                Breadcrumb::current("Graph neighborhood"),
            ],
            page_nav: self.bundle_navigation(bundle)?,
            main,
            sidebar,
            footer: "Graph context stays explicitly bounded and degradable.".to_owned(),
        }))
    }
    pub(super) fn graph_body(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex,
        context: &RenderContext,
    ) -> Result<String, RenderError> {
        let mut graph_rows = String::new();
        for concept in &bundle_index.sorted_concepts {
            let concept_route = self.routes.concept(&bundle.id, &concept.id, None)?;
            let related = context.concept_items(&bundle.id, &concept.id);
            graph_rows.push_str(&format!(
                "<article class=\"panel\"><h2><a href=\"{href}\">{title}</a></h2><p class=\"muted\">{concept_type}</p><p>{summary}</p>{related}</article>",
                href = escape_html(&concept_route.route),
                title = escape_html(concept.display_title()),
                concept_type = escape_html(&concept.concept_type),
                summary = escape_html(concept.description.as_deref().unwrap_or("No description.")),
                related = render_related_context_inline(related),
            ));
        }
        Ok(format!(
            "<section class=\"hero\"><p class=\"eyebrow\">Graph neighborhood</p><h1>{bundle}</h1><p>Related graph context is optional and never blocks core wiki reading.</p></section><section aria-labelledby=\"graph-listing\"><h2 id=\"graph-listing\">Concept neighborhoods</h2><div class=\"panel-grid\">{graph_rows}</div></section>",
            bundle = escape_html(&bundle.title),
            graph_rows = graph_rows
        ))
    }
    pub(super) fn graph_sidebar(
        &self,
        bundle: &Bundle,
        context: &RenderContext,
    ) -> Result<String, RenderError> {
        Ok(format!(
            "{}{}",
            render_link_list_panel("Bundle routes", &self.bundle_navigation(bundle)?),
            render_related_context_panel("Bundle-level context", context.bundle_items(&bundle.id)),
        ))
    }
}
