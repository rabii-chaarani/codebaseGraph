use super::*;
pub(in crate::api::core) fn execute_search(
    request: &SearchRequest,
    runtime: &RepoRuntime,
) -> Result<OperationResponse, ApiError> {
    let output_format = request.output_format;
    let options = options(request);
    let results = execute_graph_search(&runtime.db_path, &runtime.manifest_path, &options)
        .map_err(|error| ApiError::new("search_execution_failed", error.to_string()))?;
    let payload = serde_json::json!({
        "query": request.query,
        "layer": request.layer,
        "profile": request.profile,
        "limit": request.limit,
        "budget": request.budget,
        "results": results,
    });
    Ok(OperationResponse::from_payload(
        "search",
        output_format,
        payload,
    ))
}
fn options(request: &SearchRequest) -> GraphSearchRequest {
    GraphSearchRequest {
        query: request.query.clone(),
        layer: request.layer.clone(),
        limit: request.limit,
        profile: request.profile.clone(),
        budget: request.budget,
        context_limit: request.context_limit,
        max_depth: request.max_depth,
        detail: request.detail.clone(),
    }
}
