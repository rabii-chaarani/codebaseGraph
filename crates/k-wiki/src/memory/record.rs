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
        .clone()
        .ok_or_else(|| "agent memory title is missing".to_string())?;
    Ok(assemble_record(
        PageIdentity {
            memory_id,
            source_path: concept.source_path.clone(),
            bundle_id: concept.bundle_id.clone(),
            concept_id: concept.id.clone(),
        },
        title,
        concept.description.clone(),
        concept.body_markdown.clone(),
        metadata,
    ))
}

pub(crate) fn record_from_request(
    request: &RecordMemoryRequest,
    source_path: String,
) -> MemoryRecord {
    let metadata = metadata_for_record(request);
    let concept_id = source_path.trim_end_matches(".md").to_string();
    assemble_record(
        PageIdentity {
            memory_id: request.memory_id.clone(),
            source_path,
            bundle_id: request.bundle_id.clone(),
            concept_id,
        },
        request.title.clone(),
        request.description.clone(),
        request.body_markdown.clone(),
        metadata,
    )
}

struct PageIdentity {
    memory_id: String,
    source_path: String,
    bundle_id: String,
    concept_id: String,
}

fn assemble_record(
    page: PageIdentity,
    title: String,
    description: Option<String>,
    body: String,
    metadata: AgentMemoryMetadata,
) -> MemoryRecord {
    MemoryRecord {
        bundle_id: page.bundle_id,
        memory_id: page.memory_id,
        concept_id: page.concept_id,
        source_path: page.source_path,
        kind: metadata.kind,
        status: metadata.status,
        title,
        description,
        body_markdown: body,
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
