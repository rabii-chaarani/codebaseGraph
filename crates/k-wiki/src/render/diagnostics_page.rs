use super::*;
impl Renderer {
    pub(super) fn render_diagnostics_page(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex<'_>,
        stylesheet_href: &str,
    ) -> Result<RenderedPage, RenderError> {
        let route = self.routes.diagnostics(&bundle.id, None)?;
        let main = report(bundle, bundle_index);
        let sidebar = render_link_list_panel("Bundle routes", &self.bundle_navigation(bundle)?);

        Ok(self.render_layout(RenderLayout {
            kind: RouteKind::Diagnostics,
            route,
            stylesheet_href,
            title: format!("Diagnostics for {}", bundle.title),
            description: format!("Diagnostics and broken links for {}", bundle.title),
            breadcrumbs: vec![
                Breadcrumb::link("Home", &self.routes.home().route),
                Breadcrumb::link(&bundle.title, &self.routes.bundle(&bundle.id)?.route),
                Breadcrumb::current("Diagnostics"),
            ],
            page_nav: self.bundle_navigation(bundle)?,
            main,
            sidebar,
            footer: "Unsafe or unresolved links point here through stable diagnostic anchors."
                .to_owned(),
        }))
    }
}
pub(super) fn report(bundle: &Bundle, bundle_index: &BundleIndex) -> String {
    let diagnostics = render_bundle_diagnostics(bundle, &bundle_index.diagnostics());
    format!(
            "<section class=\"hero\"><p class=\"eyebrow\">Diagnostics</p><h1>{bundle}</h1><p>Broken links and validation messages remain visible instead of silently failing.</p></section>{table}",
            bundle = escape_html(&bundle.title),
            table = render_diagnostics_table(&diagnostics),
        )
}
