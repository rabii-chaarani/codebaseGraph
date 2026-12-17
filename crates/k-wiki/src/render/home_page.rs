use super::*;
impl Renderer {
    pub(super) fn render_home_page(
        &self,
        projection: &WikiProjection,
        stylesheet_href: &str,
    ) -> Result<RenderedPage, RenderError> {
        let route = self.routes.home();
        let main = self.bundle_listing(projection)?;
        let sidebar = format!(
            "<section class=\"panel\"><h2>Publication</h2><dl class=\"metadata\"><div><dt>Schema</dt><dd>{schema}</dd></div><div><dt>Generated</dt><dd>{generated_at}</dd></div><div><dt>Source revision</dt><dd>{source_revision}</dd></div></dl></section>",
            schema = projection.schema_version,
            generated_at = escape_html(&projection.generated_at),
            source_revision = escape_html(projection.source_revision.as_deref().unwrap_or("unavailable")),
        );

        Ok(self.render_layout(RenderLayout {
            kind: RouteKind::Home,
            route,
            stylesheet_href,
            title: "Knowledge Wiki".to_owned(),
            description: "Published OKF bundle index".to_owned(),
            breadcrumbs: vec![Breadcrumb::current("Home")],
            page_nav: Vec::new(),
            main,
            sidebar,
            footer: "Static routes and assets are generated without client-side code.".to_owned(),
        }))
    }
    pub(super) fn bundle_listing(
        &self,
        projection: &WikiProjection,
    ) -> Result<String, RenderError> {
        let mut bundle_cards = String::new();
        for bundle in &projection.bundles {
            let bundle_route = self.routes.bundle(&bundle.id)?;
            let directory_count = bundle.directories.len();
            let concept_count = bundle.concepts.len();
            let diagnostics_count = bundle.diagnostics.len();
            bundle_cards.push_str(&format!(
                "<article class=\"panel\"><h2><a href=\"{href}\">{title}</a></h2><p class=\"muted\">OKF {version}</p><ul class=\"meta-list\"><li>{directories} directories</li><li>{concepts} concepts</li><li>{diagnostics} diagnostics</li></ul></article>",
                href = escape_html(&bundle_route.route),
                title = escape_html(&bundle.title),
                version = escape_html(&bundle.okf_version),
                directories = directory_count,
                concepts = concept_count,
                diagnostics = diagnostics_count,
            ));
        }

        Ok(format!(
            "<section class=\"hero\"><p class=\"eyebrow\">Knowledge Wiki</p><h1>Repository bundles</h1><p>Published from normalized OKF projections with stable routes, sanitized content, and package-owned assets.</p></section><section aria-labelledby=\"bundle-listing\"><h2 id=\"bundle-listing\">Available bundles</h2><div class=\"panel-grid\">{bundle_cards}</div></section>",
            bundle_cards = bundle_cards
        ))
    }
}
