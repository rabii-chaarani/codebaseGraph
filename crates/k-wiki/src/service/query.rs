use super::*;
pub(super) fn recall_limit(limit: usize) -> usize {
    if limit == 0 {
        20
    } else {
        limit.min(20)
    }
}
pub(super) fn query_for(request: &RecallMemoryRequest) -> SearchQuery {
    SearchQuery {
        text: request.text.clone(),
        bundle: Some(request.bundle_id.clone()),
        concept_type: Some(AGENT_MEMORY_TYPE.into()),
        tags: Vec::new(),
        limit: recall_limit(request.limit),
    }
}
