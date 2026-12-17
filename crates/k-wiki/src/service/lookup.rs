use super::*;
pub(super) fn find_concept<'a>(
    projection: &'a WikiProjection,
    bundle_id: &str,
    concept_id: &str,
) -> Result<&'a crate::model::Concept, WikiApiError> {
    projection
        .bundles
        .iter()
        .find(|bundle| bundle.id == bundle_id)
        .and_then(|bundle| {
            bundle
                .concepts
                .iter()
                .find(|concept| concept.id == concept_id)
        })
        .ok_or_else(|| WikiApiError::new("concept_not_found", "concept was not found"))
}
