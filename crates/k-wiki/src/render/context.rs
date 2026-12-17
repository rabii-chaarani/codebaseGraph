use super::*;
impl RenderContext {
    pub(super) fn bundle_items<'a>(&'a self, bundle_id: &str) -> &'a [RelatedContextItem] {
        self.bundle_context
            .get(bundle_id)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub(super) fn concept_items<'a>(
        &'a self,
        bundle_id: &str,
        concept_id: &str,
    ) -> &'a [RelatedContextItem] {
        self.concept_context
            .get(bundle_id)
            .and_then(|entries| entries.get(concept_id))
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }
}
