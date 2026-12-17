use super::*;
pub(super) fn apply(
    metadata: &mut AgentMemoryMetadata,
    current_memory_id: &str,
    request: &TransitionMemoryRequest,
    replacement: Option<&MemoryRecord>,
) -> Result<(), String> {
    match request.to_status {
        MemoryStatus::Active => {
            metadata.last_verified_at = Some(request.transitioned_at.clone());
            metadata.verified_by = Some(request.actor.clone());
            metadata.superseded_by = None;
        }
        MemoryStatus::Candidate => {
            metadata.last_verified_at = None;
            metadata.verified_by = None;
            metadata.superseded_by = None;
        }
        MemoryStatus::Superseded => {
            metadata.superseded_by = Some(replacement::validated_id(
                current_memory_id,
                request,
                replacement,
            )?);
        }
        MemoryStatus::Quarantined => {}
    }

    Ok(())
}
