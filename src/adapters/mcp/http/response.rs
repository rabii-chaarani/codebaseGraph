use super::*;
pub(super) fn message(
    method: &str,
    resolved_session_id: String,
    payload: Option<serde_json::Value>,
) -> HttpResponse {
    match payload {
        Some(payload) => {
            let headers = if method == "initialize" {
                vec![("Mcp-Session-Id".to_string(), resolved_session_id)]
            } else {
                Vec::new()
            };
            HttpResponse {
                status: 200,
                payload,
                headers,
            }
        }
        None => HttpResponse {
            status: 202,
            payload: json!({}),
            headers: Vec::new(),
        },
    }
}
