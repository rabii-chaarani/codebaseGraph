use super::*;
pub(super) fn search(request: &SearchRequest) -> Result<(), ApiError> {
    validate_search_fields(&request.query, &request.detail, request.limit)?;
    validate_graph_layer(&request.layer)
}
pub(super) fn context(request: &ContextRequest) -> Result<(), ApiError> {
    if request.node_id.is_some() != request.node_type.is_some() {
        return Err(ApiError::new(
            "invalid_node_reference",
            "context operation requires both node_id and node_type",
        ));
    }
    if request.query.is_none() && request.node_id.is_none() {
        return Err(ApiError::new(
            "missing_query",
            "context operation requires a query or explicit node reference",
        ));
    }
    validate_detail_and_limit(&request.detail, request.limit)?;
    validate_graph_layer(&request.layer)?;
    validate_context_layer_target(&request.layer, request.node_type.as_deref())
}
