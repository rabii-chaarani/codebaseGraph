use super::*;
pub(super) fn find_memory_concept<'a>(
    projection: &'a WikiProjection,
    bundle_id: &str,
    memory_id: &str,
) -> Result<&'a crate::model::Concept, WikiApiError> {
    let bundle = projection
        .bundles
        .iter()
        .find(|bundle| bundle.id == bundle_id)
        .ok_or_else(|| WikiApiError::new("bundle_not_found", "bundle was not found"))?;
    let mut matches = bundle.concepts.iter().filter(|concept| {
        concept.concept_type == AGENT_MEMORY_TYPE
            && concept.id.rsplit('/').next() == Some(memory_id)
    });
    let concept = matches
        .next()
        .ok_or_else(|| WikiApiError::new("memory_not_found", "memory was not found"))?;
    if matches.next().is_some() {
        return Err(WikiApiError::new(
            "invalid_memory_request",
            "memory identity is ambiguous across kinds",
        ));
    }
    Ok(concept)
}
