use super::*;
pub(super) fn check(sources: &[MemorySource]) -> Result<(), String> {
    for source in sources {
        require_non_empty("source.kind", &source.kind)?;
        require_non_empty("source.reference", &source.reference)?;
    }
    Ok(())
}
pub(super) fn supersedes(request: &RecordMemoryRequest) -> Result<(), String> {
    for memory_id in &request.supersedes {
        validate_memory_id(memory_id)?;
        if memory_id == &request.memory_id {
            return Err("memory cannot supersede itself".into());
        }
    }
    Ok(())
}
