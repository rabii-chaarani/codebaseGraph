use super::*;
pub(in crate::api::core) fn execute_context(
    request: &ContextRequest,
    runtime: &RepoRuntime,
) -> Result<OperationResponse, ApiError> {
    let output_format = request.output_format;
    let search = options(request);
    let payload = if let (Some(node_id), Some(node_type)) =
        (request.node_id.as_ref(), request.node_type.as_ref())
    {
        let context = execute_graph_context(&runtime.db_path, node_id, node_type, &search)
            .map_err(|error| ApiError::new("context_execution_failed", error.to_string()))?;
        json!({
            "node_id": node_id,
            "node_type": node_type,
            "layer": request.layer,
            "profile": request.profile,
            "context": context,
        })
    } else {
        search_payload(request, runtime, &search)?
    };
    Ok(OperationResponse::from_payload(
        "context",
        output_format,
        payload,
    ))
}
fn options(request: &ContextRequest) -> GraphSearchRequest {
    GraphSearchRequest {
        query: request.query.clone().unwrap_or_default(),
        layer: request.layer.clone(),
        profile: request.profile.clone(),
        limit: request.limit,
        budget: request.budget,
        context_limit: request.context_limit,
        max_depth: request.max_depth,
        detail: request.detail.clone(),
    }
}
fn search_payload(
    request: &ContextRequest,
    runtime: &RepoRuntime,
    search: &GraphSearchRequest,
) -> Result<serde_json::Value, ApiError> {
    if search.query.is_empty() {
        return Err(ApiError::new(
            "context_validation_failed",
            "query is required",
        ));
    }
    let results = execute_graph_search(&runtime.db_path, &runtime.manifest_path, search)
        .map_err(|error| ApiError::new("context_execution_failed", error.to_string()))?;
    Ok(json!({
        "query": request.query,
        "layer": request.layer,
        "profile": request.profile,
        "limit": request.limit,
        "budget": request.budget,
        "results": results,
    }))
}
