use super::*;
pub(super) fn search(invocation: &OperationInvocation) -> OperationRequest {
    let arguments = &invocation.arguments;
    OperationRequest::Search(SearchRequest {
        repo: invocation.repo.clone(),
        query: argument_string(arguments, "query"),
        layer: argument_string(arguments, "layer"),
        profile: argument_string(arguments, "profile"),
        limit: argument_usize(arguments, "limit").unwrap_or(DEFAULT_SEARCH_LIMIT),
        budget: argument_usize(arguments, "budget").unwrap_or(DEFAULT_SEARCH_BUDGET),
        context_limit: argument_usize(arguments, "context_limit").unwrap_or(DEFAULT_CONTEXT_LIMIT),
        max_depth: argument_usize(arguments, "max_depth"),
        detail: argument_string(arguments, "detail"),
        output_format: invocation.output_format,
    })
}
pub(super) fn context(invocation: &OperationInvocation) -> OperationRequest {
    let arguments = &invocation.arguments;
    OperationRequest::Context(ContextRequest {
        repo: invocation.repo.clone(),
        query: argument_optional_string(arguments, "query"),
        layer: argument_string(arguments, "layer"),
        profile: argument_string(arguments, "profile"),
        limit: argument_usize(arguments, "limit").unwrap_or(DEFAULT_SEARCH_LIMIT),
        budget: argument_usize(arguments, "budget").unwrap_or(DEFAULT_SEARCH_BUDGET),
        context_limit: argument_usize(arguments, "context_limit").unwrap_or(DEFAULT_CONTEXT_LIMIT),
        max_depth: argument_usize(arguments, "max_depth"),
        detail: argument_string(arguments, "detail"),
        node_id: argument_optional_string(arguments, "node_id"),
        node_type: argument_optional_string(arguments, "node_type"),
        output_format: invocation.output_format,
    })
}
pub(super) fn query(invocation: &OperationInvocation) -> OperationRequest {
    let arguments = &invocation.arguments;
    OperationRequest::Query(QueryRequest {
        repo: invocation.repo.clone(),
        statement: argument_string(arguments, "statement"),
        parameters: arguments
            .get("parameters")
            .cloned()
            .unwrap_or_else(|| json!({})),
        limit: argument_usize(arguments, "limit").unwrap_or(DEFAULT_QUERY_LIMIT),
        output_format: invocation.output_format,
    })
}
