use super::*;
impl Renderer {
    pub(super) fn render_directory_page(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex<'_>,
        directory: &Directory,
        context: &RenderContext,
        stylesheet_href: &str,
    ) -> Result<RenderedPage, RenderError> {
        let route = self.routes.directory(&bundle.id, &directory.path)?;
        let title = title(&directory.title, &directory.path);
        let main = self.render_directory_body(bundle, bundle_index, directory)?;
        let sidebar = self.directory_sidebar(bundle, context)?;
        Ok(self.render_layout(RenderLayout {
            kind: RouteKind::Directory,
            route,
            stylesheet_href,
            title: title.clone(),
            description: directory
                .description
                .clone()
                .unwrap_or_else(|| format!("Directory view for {}", directory.path)),
            breadcrumbs: self.directory_breadcrumbs(bundle, directory)?,
            page_nav: self.bundle_navigation(bundle)?,
            main,
            sidebar,
            footer: "Directory pages expose authored or synthetic indexes with deterministic hierarchy ordering."
                .to_owned(),
        }))
    }

    pub(super) fn directory_sidebar(
        &self,
        bundle: &Bundle,
        context: &RenderContext,
    ) -> Result<String, RenderError> {
        Ok(format!(
            "{}{}",
            render_link_list_panel("Bundle routes", &self.bundle_navigation(bundle)?),
            render_related_context_panel("Related graph context", context.bundle_items(&bundle.id)),
        ))
    }
}
pub(super) fn title(title: &str, path: &str) -> String {
    if title.is_empty() {
        path.to_owned()
    } else {
        title.to_owned()
    }
}
