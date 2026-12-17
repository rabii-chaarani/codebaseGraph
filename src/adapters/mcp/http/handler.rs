use super::*;
pub(in crate::adapters) fn handle_mcp_http_request(
    options: &McpHttpOptions,
    state: &mut McpHttpState,
    request: HttpRequest,
) -> HttpResponse {
    let started = Instant::now();
    let message = match validate_mcp_http_request(options, &request) {
        Ok(message) => message,
        Err(response) => return response,
    };
    let execution_context = match request_execution_context(&request, &message, started) {
        Ok(context) => context,
        Err(response) => return response,
    };
    handle_mcp_http_request_with_context(options, state, request, message, execution_context)
}

pub(crate) fn handle_mcp_http_request_with_context(
    options: &McpHttpOptions,
    state: &mut McpHttpState,
    request: HttpRequest,
    message: serde_json::Value,
    execution_context: ExecutionContext,
) -> HttpResponse {
    let method = message["method"].as_str().unwrap_or_default().to_owned();
    let (id, session) = match session::open(
        state,
        &method,
        request.header("mcp-session-id"),
        message["id"].clone(),
    ) {
        Ok(session) => session,
        Err(response) => return response,
    };
    let payload =
        handle_mcp_message_with_context(message, session, &options.serve, execution_context);
    response::message(&method, id, payload)
}
