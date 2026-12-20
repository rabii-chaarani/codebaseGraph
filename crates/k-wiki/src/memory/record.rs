mod page_content;
use super::*;
use page_content::PageContent;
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
        .clone()
        .ok_or_else(|| "agent memory title is missing".to_string())?;
    Ok(PageContent {
        bundle_id: concept.bundle_id.clone(),
        concept_id: concept.id.clone(),
        title,
        description: concept.description.clone(),
        body: concept.body_markdown.clone(),
    }
    .into_record(memory_id, concept.source_path.clone(), metadata))
}

pub(crate) fn record_from_request(
    request: &RecordMemoryRequest,
    source_path: String,
) -> MemoryRecord {
    let metadata = metadata_for_record(request);
    PageContent {
        bundle_id: request.bundle_id.clone(),
        concept_id: source_path.trim_end_matches(".md").to_string(),
        title: request.title.clone(),
        description: request.description.clone(),
        body: request.body_markdown.clone(),
    }
    .into_record(request.memory_id.clone(), source_path, metadata)
}
