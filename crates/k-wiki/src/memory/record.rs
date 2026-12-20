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
    let title = concept
        .title
        .as_deref()
        .ok_or_else(|| "agent memory title is missing".to_string())?;
    Ok(PageContent {
        bundle_id: &concept.bundle_id,
        concept_id: concept.id.clone(),
        title,
        description: &concept.description,
        body: &concept.body_markdown,
    }
    .into_record(memory_id, concept.source_path.clone(), metadata))
}

pub(crate) fn record_from_request(
    request: &RecordMemoryRequest,
    source_path: String,
) -> MemoryRecord {
    let metadata = metadata_for_record(request);
    PageContent {
        bundle_id: &request.bundle_id,
        concept_id: source_path.trim_end_matches(".md").to_string(),
        title: &request.title,
        description: &request.description,
        body: &request.body_markdown,
    }
    .into_record(request.memory_id.clone(), source_path, metadata)
}

struct PageContent<'a> {
    bundle_id: &'a str,
    concept_id: String,
    title: &'a str,
    description: &'a Option<String>,
    body: &'a str,
}
impl PageContent<'_> {
    fn into_record(
        self,
        memory_id: String,
        source_path: String,
        metadata: AgentMemoryMetadata,
    ) -> MemoryRecord {
        MemoryRecord {
            bundle_id: self.bundle_id.to_owned(),
            memory_id,
            concept_id: self.concept_id,
            source_path,
            kind: metadata.kind,
            status: metadata.status,
            title: self.title.to_owned(),
            description: self.description.clone(),
            body_markdown: self.body.to_owned(),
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
