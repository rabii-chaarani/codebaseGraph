use super::*;
pub(crate) fn record_from_concept(concept: &Concept) -> Result<MemoryRecord, String> {
    let metadata = metadata_from_concept(concept)?;
    record_from_metadata(concept, metadata)
}

pub(crate) fn record_from_metadata(
    concept: &Concept,
    metadata: AgentMemoryMetadata,
) -> Result<MemoryRecord, String> {
    let memory_id = memory_id_from_concept(concept, metadata.kind)?;
    Ok(MemoryRecord {
        bundle_id: concept.bundle_id.clone(),
        memory_id,
        concept_id: concept.id.clone(),
        source_path: concept.source_path.clone(),
        kind: metadata.kind,
        status: metadata.status,
        title: concept
            .title
            .clone()
            .ok_or_else(|| "agent memory title is missing".to_string())?,
        description: concept.description.clone(),
        body_markdown: concept.body_markdown.clone(),
        owner: metadata.owner,
        created_at: metadata.created_at,
        last_verified_at: metadata.last_verified_at,
        verified_by: metadata.verified_by,
        review_after: metadata.review_after,
        supersedes: metadata.supersedes,
        superseded_by: metadata.superseded_by,
        sources: metadata.sources,
        history: metadata.history,
    })
}

pub(crate) fn record_from_request(
    request: &RecordMemoryRequest,
    source_path: String,
) -> MemoryRecord {
    let metadata = metadata_for_record(request);
    MemoryRecord {
        bundle_id: request.bundle_id.clone(),
        memory_id: request.memory_id.clone(),
        concept_id: source_path.trim_end_matches(".md").to_string(),
        source_path,
        kind: request.kind,
        status: metadata.status,
        title: request.title.clone(),
        description: request.description.clone(),
        body_markdown: request.body_markdown.clone(),
        owner: metadata.owner,
        created_at: metadata.created_at,
        last_verified_at: metadata.last_verified_at,
        verified_by: metadata.verified_by,
        review_after: metadata.review_after,
        supersedes: metadata.supersedes,
        superseded_by: metadata.superseded_by,
        sources: metadata.sources,
        history: metadata.history,
    }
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
