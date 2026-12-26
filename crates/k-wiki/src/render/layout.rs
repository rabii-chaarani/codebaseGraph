use super::*;
impl Renderer {
    pub(super) fn render_layout(&self, layout: RenderLayout<'_>) -> RenderedPage {
        let title = if self.options.base_path.is_empty() {
            layout.title.clone()
        } else {
            format!(
                "{} | {}",
                layout.title,
                self.options.base_path.trim_matches('/')
            )
        };
        let body = fill_template(&layout, &title);
        RenderedPage {
            kind: layout.kind,
            title: layout.title,
            route: layout.route.route,
            output_path: layout.route.output_path,
            html: body,
        }
    }
}
fn fill_template(layout: &RenderLayout<'_>, title: &str) -> String {
    PAGE_TEMPLATE
        .replace("__PAGE_TITLE__", &escape_html(title))
        .replace(
            "__META_DESCRIPTION__",
            &escape_attribute(&layout.description),
        )
        .replace(
            "__STYLESHEET_HREF__",
            &escape_attribute(layout.stylesheet_href),
        )
        .replace("__BREADCRUMBS__", &render_breadcrumbs(&layout.breadcrumbs))
        .replace(
            "__PAGE_NAV__",
            &render_link_list_nav("Page navigation", &layout.page_nav),
        )
        .replace("__MAIN_CONTENT__", &layout.main)
        .replace("__SIDEBAR__", &layout.sidebar)
        .replace("__FOOTER__", &escape_html(&layout.footer))
}
