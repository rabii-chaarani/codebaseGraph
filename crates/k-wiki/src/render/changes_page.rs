use super::*;
impl Renderer {
    pub(super) fn render_changes_page(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex<'_>,
        stylesheet_href: &str,
    ) -> Result<RenderedPage, RenderError> {
        let route = self.routes.changes(&bundle.id)?;
        let main = timeline(bundle, bundle_index);
        let sidebar = render_link_list_panel("Bundle routes", &self.bundle_navigation(bundle)?);

        Ok(self.render_layout(RenderLayout {
            kind: RouteKind::Changes,
            route,
            stylesheet_href,
            title: format!("Changes for {}", bundle.title),
            description: format!("Recent changes for {}", bundle.title),
            breadcrumbs: vec![
                Breadcrumb::link("Home", &self.routes.home().route),
                Breadcrumb::link(&bundle.title, &self.routes.bundle(&bundle.id)?.route),
                Breadcrumb::current("Changes"),
            ],
            page_nav: self.bundle_navigation(bundle)?,
            main,
            sidebar,
            footer: "Change aggregation stays deterministic across authored logs and timestamped concepts."
                .to_owned(),
        }))
    }
}
pub(super) fn timeline(bundle: &Bundle, bundle_index: &BundleIndex) -> String {
    let rows = rows(bundle_index);
    format!(
            "<section class=\"hero\"><p class=\"eyebrow\">Recent changes</p><h1>{bundle}</h1><p>Scoped log entries and timestamped concepts sorted newest first.</p></section><section aria-labelledby=\"change-list\"><h2 id=\"change-list\">Published activity</h2><ol class=\"timeline\">{rows}</ol></section>",
            bundle = escape_html(&bundle.title),
            rows = rows
        )
}
pub(super) fn rows(bundle_index: &BundleIndex) -> String {
    let mut items = bundle_index.change_entries.clone();
    items.sort_by(|left, right| right.sort_key.cmp(&left.sort_key));

    let mut rows = String::new();
    for item in items {
        rows.push_str(&format!(
                "<li><article><h2>{title}</h2><p class=\"muted\">{date}</p><p>{summary}</p>{link}</article></li>",
                title = escape_html(&item.title),
                date = escape_html(&item.date),
                summary = escape_html(&item.summary),
                link = item
                    .href
                    .map(|href| format!("<p><a href=\"{}\">Open</a></p>", escape_html(&href)))
                    .unwrap_or_default(),
            ));
    }

    rows
}
