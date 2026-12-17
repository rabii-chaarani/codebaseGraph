use super::*;
impl Renderer {
    pub fn render_site(
        &self,
        projection: &WikiProjection,
        context: &RenderContext,
    ) -> Result<RenderSite, RenderError> {
        let stylesheet = self.routes.asset(STYLESHEET_PATH)?;
        let mut pages = Vec::new();

        pages.push(self.render_home_page(projection, &stylesheet.route)?);

        for bundle in &projection.bundles {
            self.append_bundle(&mut pages, bundle, context, &stylesheet.route)?;
        }
        pages.sort_by(|left, right| left.route.cmp(&right.route));
        self.finish_site(pages, stylesheet)
    }
    pub(super) fn finish_site(
        &self,
        pages: Vec<RenderedPage>,
        stylesheet: RouteTarget,
    ) -> Result<RenderSite, RenderError> {
        let mut manifest_entries = manifest_entries(&pages);
        let mut assets = vec![stylesheet_asset(stylesheet)];
        let manifest_route = self.routes.asset(ROUTE_MANIFEST_PATH)?;
        manifest_entries.push(ManifestEntry {
            kind: RouteKind::Manifest,
            route: manifest_route.route.clone(),
            output_path: manifest_route.output_path.to_string_lossy().into_owned(),
            title: "Route manifest".to_owned(),
        });

        let manifest = RouteManifest {
            entries: manifest_entries,
        };

        assets.push(manifest_asset(&manifest, manifest_route)?);
        assets.sort_by(|left, right| left.route.cmp(&right.route));

        Ok(RenderSite {
            pages,
            assets,
            manifest,
        })
    }
}
fn stylesheet_asset(stylesheet: RouteTarget) -> RenderedAsset {
    RenderedAsset {
        route: stylesheet.route,
        output_path: stylesheet.output_path,
        content_type: "text/css; charset=utf-8".to_owned(),
        bytes: WIKI_STYLESHEET.as_bytes().to_vec(),
    }
}
