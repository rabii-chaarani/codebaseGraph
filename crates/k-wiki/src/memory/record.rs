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
        let AgentMemoryMetadata {
            kind,
            status,
            owner,
            created_at,
            last_verified_at,
            verified_by,
            review_after,
            supersedes,
            superseded_by,
            sources,
            history,
            ..
        } = metadata;
        MemoryRecord {
            bundle_id: self.bundle_id.to_owned(),
            memory_id,
            concept_id: self.concept_id,
            source_path,
            kind,
            status,
            title: self.title.to_owned(),
            description: self.description.clone(),
            body_markdown: self.body.to_owned(),
            owner,
            created_at,
            last_verified_at,
            verified_by,
            review_after,
            supersedes,
            superseded_by,
            sources,
            history,
        }
    }
}
