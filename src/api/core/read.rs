use crate::api::context::RepoRuntime;
use crate::api::contracts::{
    ApiError, ContextRequest, OperationResponse, QueryRequest, SearchRequest,
};
use crate::api::graph_read::{
    execute_graph_context, execute_graph_search, execute_read_only_query,
    validate_read_only_statement, GraphSearchRequest,
};
use serde_json::json;

pub(super) fn execute_search(
    request: &SearchRequest,
    runtime: &RepoRuntime,
) -> Result<OperationResponse, ApiError> {
    let output_format = request.output_format;
    let options = GraphSearchRequest {
        query: request.query.clone(),
        layer: request.layer.clone(),
        limit: request.limit,
        profile: request.profile.clone(),
        budget: request.budget,
        context_limit: request.context_limit,
        max_depth: request.max_depth,
        detail: request.detail.clone(),
    };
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

pub(super) fn execute_context(
    request: &ContextRequest,
    runtime: &RepoRuntime,
) -> Result<OperationResponse, ApiError> {
    let output_format = request.output_format;
    let search = GraphSearchRequest {
        query: request.query.clone().unwrap_or_default(),
        layer: request.layer.clone(),
        profile: request.profile.clone(),
        limit: request.limit,
        budget: request.budget,
        context_limit: request.context_limit,
        max_depth: request.max_depth,
        detail: request.detail.clone(),
    };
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
        if search.query.is_empty() {
            return Err(ApiError::new(
                "context_validation_failed",
                "query is required",
            ));
        }
        let results = execute_graph_search(&runtime.db_path, &runtime.manifest_path, &search)
            .map_err(|error| ApiError::new("context_execution_failed", error.to_string()))?;
        json!({
            "query": request.query,
            "layer": request.layer,
            "profile": request.profile,
            "limit": request.limit,
            "budget": request.budget,
            "results": results,
        })
    };
    Ok(OperationResponse::from_payload(
        "context",
        output_format,
        payload,
    ))
}

pub(super) fn execute_query(
    request: &QueryRequest,
    runtime: &RepoRuntime,
) -> Result<OperationResponse, ApiError> {
    validate_read_only_statement(&request.statement)
        .map_err(|error| ApiError::new("query_validation_failed", error.to_string()))?;
    let output_format = request.output_format;
    let parameters = request
        .parameters
        .as_object()
        .expect("normalized query parameters must be an object")
        .clone();
    let (rows, truncated) = execute_read_only_query(
        &runtime.db_path,
        &request.statement,
        &parameters,
        request.limit,
    )
    .map_err(|error| ApiError::new("query_execution_failed", error.to_string()))?;
    let payload = serde_json::json!({
        "statement": request.statement,
        "row_count": rows.len(),
        "rows": rows,
        "truncated": truncated,
    });
    Ok(OperationResponse::from_payload(
        "query",
        output_format,
        payload,
    ))
}
