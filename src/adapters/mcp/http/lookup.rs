use super::*;
pub(super) enum SessionRequest {
    Create,
    Existing(String),
}
pub(super) fn resolve_session_request(
    state: &McpHttpState,
    method: &str,
    session_id: Option<&str>,
    request_id: serde_json::Value,
) -> Result<SessionRequest, HttpResponse> {
    match session_id {
        Some(session_id) if state.sessions.contains_key(session_id) => {
            Ok(SessionRequest::Existing(session_id.to_string()))
        }
        Some(_) => Err(session_header_error(404, request_id)),
        None if method == "initialize" => Ok(SessionRequest::Create),
        None => Err(session_header_error(400, request_id)),
    }
}

pub(super) fn session_header_error(status: u16, request_id: serde_json::Value) -> HttpResponse {
    HttpResponse::json(
        status,
        rpc_error(request_id, -32002, "MCP session is not initialized"),
    )
}
