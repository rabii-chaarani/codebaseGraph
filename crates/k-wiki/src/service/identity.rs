use super::*;
pub(super) fn check_identity(
    bundle: &crate::model::Bundle,
    request: &RecordMemoryRequest,
) -> Result<(), WikiApiError> {
    if bundle.concepts.iter().any(|concept| {
        concept.concept_type == AGENT_MEMORY_TYPE
            && concept.id.rsplit('/').next() == Some(request.memory_id.as_str())
    }) {
        return Err(WikiApiError::new(
            "memory_exists",
            "memory identity already exists in the bundle",
        ));
    }
    Ok(())
}
