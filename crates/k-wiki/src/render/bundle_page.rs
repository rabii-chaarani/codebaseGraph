use super::*;
impl Renderer {
    pub(super) fn bundle_breadcrumbs(
        &self,
        bundle: &Bundle,
    ) -> Result<Vec<Breadcrumb>, RenderError> {
        Ok(vec![
            Breadcrumb::link("Home", &self.routes.home().route),
            Breadcrumb::link(&bundle.title, &self.routes.bundle(&bundle.id)?.route),
        ])
    }

    pub(super) fn render_bundle_page(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex<'_>,
        context: &RenderContext,
        stylesheet_href: &str,
    ) -> Result<RenderedPage, RenderError> {
        let route = self.routes.bundle(&bundle.id)?;
        let main = self.overview(bundle, bundle_index)?;
        let sidebar = self.bundle_sidebar(bundle, bundle_index, context)?;
        Ok(self.render_layout(RenderLayout {
            kind: RouteKind::Bundle,
            route,
            stylesheet_href,
            title: bundle.title.clone(),
            description: format!("Bundle overview for {}", bundle.title),
            breadcrumbs: vec![
                Breadcrumb::link("Home", &self.routes.home().route),
                Breadcrumb::current(&bundle.title),
            ],
            page_nav: self.bundle_navigation(bundle)?,
            main,
            sidebar,
            footer: "Core reading and navigation stay available without JavaScript.".to_owned(),
        }))
    }

    pub(super) fn overview(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex,
    ) -> Result<String, RenderError> {
        let root_directory = bundle_index.root_directory();
        let root_body = root_directory
            .map(|directory| self.render_directory_body(bundle, bundle_index, directory))
            .transpose()?
            .unwrap_or_else(String::new);

        Ok(format!(
            "<section class=\"hero\"><p class=\"eyebrow\">Bundle</p><h1>{title}</h1><p>{description}</p></section><section aria-labelledby=\"bundle-summary\"><h2 id=\"bundle-summary\">Summary</h2><dl class=\"metadata\"><div><dt>Bundle id</dt><dd><code>{bundle_id}</code></dd></div><div><dt>Root path</dt><dd><code>{root_path}</code></dd></div><div><dt>OKF version</dt><dd>{okf_version}</dd></div><div><dt>Source revision</dt><dd>{source_revision}</dd></div></dl></section>{root_body}<section aria-labelledby=\"bundle-facets\"><h2 id=\"bundle-facets\">Browse by facet</h2><div class=\"panel-grid\">{type_panel}{tag_panel}</div></section>",
            title = escape_html(&bundle.title),
            description = escape_html(root_directory.and_then(|directory| directory.description.as_deref()).unwrap_or("Bundle overview and stable navigation.")),
            bundle_id = escape_html(&bundle.id),
            root_path = escape_html(&bundle.root_path),
            okf_version = escape_html(&bundle.okf_version),
            source_revision = escape_html(bundle.source_revision.as_deref().unwrap_or("unavailable")),
            root_body = root_body,
            type_panel = self.render_facet_panel(bundle, bundle_index, FacetKind::Type)?,
            tag_panel = self.render_facet_panel(bundle, bundle_index, FacetKind::Tag)?,
        ))
    }
    pub(super) fn bundle_sidebar(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex,
        context: &RenderContext,
    ) -> Result<String, RenderError> {
        Ok(format!(
            "{}{}{}",
            render_link_list_panel("Primary routes", &self.bundle_navigation(bundle)?),
            render_related_context_panel("Related graph context", context.bundle_items(&bundle.id)),
            render_link_list_panel(
                "Top concepts",
                &self.bundle_top_concepts(bundle, bundle_index)?
            ),
        ))
    }
}
