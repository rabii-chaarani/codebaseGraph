use super::*;
pub(super) fn replacement(
    projection: &WikiProjection,
    request: &TransitionMemoryRequest,
) -> Result<Option<MemoryRecord>, WikiApiError> {
    request
        .replacement_id
        .as_deref()
        .map(|replacement_id| {
            validate_memory_id(replacement_id)
                .map_err(|message| memory_error("invalid_memory_request", message))?;
            let concept = find_memory_concept(projection, &request.bundle_id, replacement_id)?;
            record_from_concept(concept)
                .map_err(|message| memory_error("invalid_memory_metadata", message))
        })
        .transpose()
}
