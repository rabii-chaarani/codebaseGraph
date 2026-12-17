use super::lookup::*;
use super::*;
pub(crate) fn prepare_deferred_tool_call(
    options: &McpHttpOptions,
    state: &McpHttpState,
    request: &HttpRequest,
    accepted_at: Instant,
) -> Result<Option<(serde_json::Value, ExecutionContext)>, HttpResponse> {
    let message = validate_mcp_http_request(options, request)?;
    let method = message
        .get("method")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("");
    let context = request_execution_context(request, &message, accepted_at)?;
    if method != "tools/call" {
        return Ok(None);
    }
    check_session(state, method, request, message["id"].clone())?;
    Ok(Some((message, context)))
}
fn check_session(
    state: &McpHttpState,
    method: &str,
    request: &HttpRequest,
    request_id: serde_json::Value,
) -> Result<(), HttpResponse> {
    let session_request = resolve_session_request(
        state,
        method,
        request.header("mcp-session-id"),
        request_id.clone(),
    )?;
    let SessionRequest::Existing(session_id) = session_request else {
        return Err(session_header_error(400, request_id));
    };
    let session_is_ready = state
        .sessions
        .get(&session_id)
        .is_some_and(|session| session.protocol_version.is_some());
    if !session_is_ready {
        return Err(HttpResponse::json(
            400,
            rpc_error(request_id, -32002, "MCP session is not initialized"),
        ));
    }
    Ok(())
}
