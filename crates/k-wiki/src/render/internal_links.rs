use super::*;
impl Renderer {
    pub(super) fn resolve_internal_link(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex<'_>,
        concept: &Concept,
        link: &Link,
    ) -> Result<String, RenderError> {
        let Some(target_id) = link.normalized_target_id.as_deref() else {
            let current = self
                .routes
                .concept(&bundle.id, &concept.id, link.fragment.as_deref())?;
            return Ok(current.route);
        };

        let diagnostics_route = self.routes.diagnostics(&bundle.id, None)?;

        let target = bundle_index.concepts.get(target_id);
        if !valid_target(target.copied(), link.fragment.as_deref()) {
            return Ok(format!(
                "{}#{}",
                diagnostics_route.route,
                broken_link_anchor(&concept.id, &link.raw_href)
            ));
        }
        Ok(self
            .routes
            .concept(&bundle.id, target_id, link.fragment.as_deref())?
            .route)
    }
}
pub(super) fn valid_target(target: Option<&Concept>, fragment: Option<&str>) -> bool {
    let Some(target) = target else {
        return false;
    };
    fragment.is_none_or(|id| target.headings.iter().any(|h| h.id == id))
}
