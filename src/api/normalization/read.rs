use super::*;
pub(super) fn search(invocation: &OperationInvocation) -> OperationRequest {
    let arguments = &invocation.arguments;
    OperationRequest::Search(search_options(
        invocation,
        argument_string(arguments, "query"),
    ))
}
pub(super) fn context(invocation: &OperationInvocation) -> OperationRequest {
    let arguments = &invocation.arguments;
    let options = search_options(invocation, String::new());
    OperationRequest::Context(ContextRequest {
        repo: options.repo,
        query: argument_optional_string(arguments, "query"),
        layer: options.layer,
        profile: options.profile,
        limit: options.limit,
        budget: options.budget,
        context_limit: options.context_limit,
        max_depth: options.max_depth,
        detail: options.detail,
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

fn search_options(invocation: &OperationInvocation, query: String) -> SearchRequest {
    let arguments = &invocation.arguments;
    SearchRequest {
        repo: invocation.repo.clone(),
        query,
        layer: argument_string(arguments, "layer"),
        profile: argument_string(arguments, "profile"),
        limit: argument_usize(arguments, "limit").unwrap_or(DEFAULT_SEARCH_LIMIT),
        budget: argument_usize(arguments, "budget").unwrap_or(DEFAULT_SEARCH_BUDGET),
        context_limit: argument_usize(arguments, "context_limit").unwrap_or(DEFAULT_CONTEXT_LIMIT),
        max_depth: argument_usize(arguments, "max_depth"),
        detail: argument_string(arguments, "detail"),
        output_format: invocation.output_format,
    }
}
