use super::*;
pub(crate) fn graph_busy_response(request: &HttpRequest) -> HttpResponse {
    tool_error_response(
        request,
        ApiError::new("graph_busy", "graph executor is busy; retry the request")
            .with_details(json!({"retryable": true}))
            .retryable(true),
    )
}

pub(crate) fn deadline_tool_response(request: &HttpRequest) -> HttpResponse {
    tool_error_response(request, ExecutionContext::expired_error())
}

fn tool_error_response(request: &HttpRequest, error: ApiError) -> HttpResponse {
    let parsed = parse_mcp_payload(&request.body).ok();
    let request_id = parsed
        .as_ref()
        .and_then(|message| message.get("id"))
        .cloned()
        .unwrap_or(serde_json::Value::Null);
    let params = parsed.as_ref().and_then(|message| message.get("params"));
    let tool_name = params
        .and_then(|params| params.get("name"))
        .and_then(serde_json::Value::as_str)
        .unwrap_or("");
    let arguments = params
        .and_then(|params| params.get("arguments"))
        .cloned()
        .unwrap_or_else(|| json!({}));
    let result = super::super::tools::mcp_tool_error_result(tool_name, &arguments, &error)
        .unwrap_or_else(
            |message| json!({"content":[{"type":"text","text":message}],"isError":true}),
        );
    HttpResponse::json(
        200,
        json!({"jsonrpc":"2.0","id":request_id,"result":result}),
    )
}
