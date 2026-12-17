use super::*;
pub(super) fn memory_page(
    request: &RecordMemoryRequest,
) -> Result<CreatePageRequest, WikiApiError> {
    let metadata = metadata_for_record(request);
    let mut extensions = BTreeMap::new();
    extensions.insert(
        AGENT_MEMORY_EXTENSION.into(),
        metadata_to_yaml(&metadata)
            .map_err(|message| memory_error("invalid_memory_metadata", message))?,
    );
    Ok(CreatePageRequest {
        bundle_id: request.bundle_id.clone(),
        page_path: memory_page_path(request.kind, &request.memory_id),
        concept_type: AGENT_MEMORY_TYPE.into(),
        title: Some(request.title.clone()),
        description: request.description.clone(),
        resource: None,
        tags: request.tags.clone(),
        timestamp: Some(request.created_at.clone()),
        extensions,
        body_markdown: Some(request.body_markdown.clone()),
    })
}
