use super::*;
impl LocalWikiService {
    pub(super) fn transition_memory(
        &self,
        request: &TransitionMemoryRequest,
    ) -> Result<MemoryRecord, WikiApiError> {
        validate_memory_id(&request.memory_id)
            .map_err(|message| memory_error("invalid_memory_request", message))?;
        let projection = self.projection()?;
        let concept = find_memory_concept(&projection, &request.bundle_id, &request.memory_id)?;
        let mut metadata = metadata_from_concept(concept)
            .map_err(|message| memory_error("invalid_memory_metadata", message))?;
        let replacement = replacement(&projection, request)?;
        apply_transition(
            &mut metadata,
            &request.memory_id,
            request,
            replacement.as_ref(),
        )
        .map_err(|message| memory_error("invalid_memory_transition", message))?;
        let extensions = extensions(concept, &metadata)?;
        self.save_memory(request, concept, extensions)?;
        let record = record_from_metadata(concept, metadata)
            .map_err(|message| memory_error("invalid_memory_metadata", message))?;
        Ok(record)
    }
}
