use super::*;
pub(crate) fn metadata_from_concept(concept: &Concept) -> Result<AgentMemoryMetadata, String> {
    if concept.concept_type != AGENT_MEMORY_TYPE {
        return Err("concept is not agent memory".into());
    }
    let value = concept
        .extensions
        .get(AGENT_MEMORY_EXTENSION)
        .ok_or_else(|| "agent memory metadata is missing".to_string())?;
    let metadata = metadata_from_value(value)?;
    let memory_id = memory_id_from_concept(concept, metadata.kind)?;
    validate_memory_id(&memory_id)?;
    Ok(metadata)
}
