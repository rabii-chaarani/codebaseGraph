use super::*;
impl Renderer {
    pub(super) fn render_concept_body(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex<'_>,
        concept: &Concept,
    ) -> Result<String, RenderError> {
        let diagnostics_route = self.routes.diagnostics(&bundle.id, None)?;
        let mut link_targets = HashMap::new();
        for link in &concept.outbound_links {
            let target = match link.status {
                LinkStatus::External => LinkTarget::href(link.raw_href.clone()),
                LinkStatus::Resolved => {
                    let href = self.resolve_internal_link(bundle, bundle_index, concept, link)?;
                    LinkTarget::href(href)
                }
                LinkStatus::Broken | LinkStatus::Rejected => LinkTarget::href(format!(
                    "{}#{}",
                    diagnostics_route.route,
                    broken_link_anchor(&concept.id, &link.raw_href)
                )),
            };
            link_targets.insert(link.raw_href.clone(), target);
        }

        sanitize_markdown(&concept.body_markdown, &link_targets, &concept.headings)
    }
}
