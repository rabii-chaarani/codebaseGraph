use super::lookup::*;
use super::*;
fn map_session_id_generation(
    result: Result<String, SessionIdGenerationError>,
    request_id: serde_json::Value,
) -> Result<String, HttpResponse> {
    result.map_err(|_| {
        HttpResponse::json(
            500,
            rpc_error(request_id, -32603, "Failed to generate MCP session ID"),
        )
    })
}

pub(super) fn create_session_with<F, E>(
    state: &mut McpHttpState,
    request_id: serde_json::Value,
    fill_random: F,
) -> Result<(String, &mut super::super::McpSession), HttpResponse>
where
    F: FnOnce(&mut [u8]) -> Result<(), E>,
{
    let session_id =
        map_session_id_generation(state.next_session_id_with(fill_random), request_id)?;
    let session = state.sessions.entry(session_id.clone()).or_default();
    Ok((session_id, session))
}

pub(super) fn open<'a>(
    state: &'a mut McpHttpState,
    method: &str,
    session_id: Option<&str>,
    request_id: serde_json::Value,
) -> Result<(String, &'a mut super::super::McpSession), HttpResponse> {
    match resolve_session_request(state, method, session_id, request_id.clone())? {
        SessionRequest::Existing(id) => {
            let session = state.sessions.entry(id.clone()).or_default();
            Ok((id, session))
        }
        SessionRequest::Create => create_session_with(state, request_id, |bytes| {
            getrandom::fill(bytes).map_err(|_| ())
        }),
    }
}
