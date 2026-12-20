use super::*;
pub(crate) fn validate_record_request(request: &RecordMemoryRequest) -> Result<(), String> {
    require_non_empty("bundle_id", &request.bundle_id)?;
    validate_memory_id(&request.memory_id)?;
    require_non_empty("title", &request.title)?;
    require_non_empty("body_markdown", &request.body_markdown)?;
    require_non_empty("owner", &request.owner)?;
    require_non_empty("created_at", &request.created_at)?;
    if request.sources.is_empty() {
        return Err("memory sources must not be empty".into());
    }
    sources::check(&request.sources)?;
    sources::supersedes(request)
}
pub(crate) fn metadata_for_record(request: &RecordMemoryRequest) -> AgentMemoryMetadata {
    AgentMemoryMetadata {
        version: AGENT_MEMORY_VERSION,
        kind: request.kind,
        scope: REPOSITORY_MEMORY_SCOPE.into(),
        status: MemoryStatus::Candidate,
        owner: request.owner.clone(),
        created_at: request.created_at.clone(),
        last_verified_at: None,
        verified_by: None,
        review_after: request.review_after.clone(),
        supersedes: request.supersedes.clone(),
        superseded_by: None,
        sources: request.sources.clone(),
        history: Vec::new(),
    }
}
