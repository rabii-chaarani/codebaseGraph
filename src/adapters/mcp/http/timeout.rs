use super::*;
pub(super) fn request_execution_context(
    request: &HttpRequest,
    message: &serde_json::Value,
    accepted_at: Instant,
) -> Result<ExecutionContext, HttpResponse> {
    let Some(raw_timeout) = request.header(HOOK_TIMEOUT_HEADER) else {
        return Ok(ExecutionContext::default());
    };
    let method = message["method"].as_str().unwrap_or_default();
    let tool_name = message["params"]["name"].as_str().unwrap_or_default();
    let invalid =
        |reason: &str| HttpResponse::json(400, rpc_error(message["id"].clone(), -32602, reason));
    if method != "tools/call" || !matches!(tool_name, "graph_health" | "graph_search") {
        return Err(invalid(
            "timeout header is supported only for graph_health and graph_search",
        ));
    }
    let timeout = parse(raw_timeout)
        .ok_or_else(|| invalid("timeout header must be a positive integer in milliseconds"))?;
    Ok(ExecutionContext {
        deadline: Some(accepted_at.checked_add(timeout).unwrap_or(accepted_at)),
    })
}
pub(super) fn parse(raw: &str) -> Option<Duration> {
    raw.parse::<u64>()
        .ok()
        .filter(|value| *value > 0)
        .map(|ms| Duration::from_millis(ms).min(MAX_HOOK_TIMEOUT))
}
