use super::*;
pub(super) fn validate(metadata: &AgentMemoryMetadata) -> Result<(), String> {
    if metadata.status == MemoryStatus::Active
        && (metadata
            .last_verified_at
            .as_deref()
            .is_none_or(str::is_empty)
            || metadata.verified_by.as_deref().is_none_or(str::is_empty))
    {
        return Err("active agent memory requires verification metadata".into());
    }
    if metadata.status == MemoryStatus::Superseded
        && metadata.superseded_by.as_deref().is_none_or(str::is_empty)
    {
        return Err("superseded agent memory requires superseded_by".into());
    }
    Ok(())
}
pub(super) fn allowed(from: MemoryStatus, to: MemoryStatus) -> bool {
    matches!(
        (from, to),
        (MemoryStatus::Candidate, MemoryStatus::Active)
            | (MemoryStatus::Candidate, MemoryStatus::Quarantined)
            | (MemoryStatus::Active, MemoryStatus::Superseded)
            | (MemoryStatus::Active, MemoryStatus::Quarantined)
            | (MemoryStatus::Quarantined, MemoryStatus::Candidate)
    )
}
