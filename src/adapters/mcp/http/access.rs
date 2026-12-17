use super::*;
pub(super) fn check(options: &McpHttpOptions, request: &HttpRequest) -> Result<(), HttpResponse> {
    if request.path != options.endpoint_path {
        return Err(HttpResponse::json(
            404,
            rpc_error(serde_json::Value::Null, -32601, "MCP endpoint not found"),
        ));
    }
    if request.method != "POST" {
        return Err(HttpResponse {
            status: 405,
            payload: json!({}),
            headers: vec![("Allow".to_string(), "POST".to_string())],
        });
    }
    if !origin::valid_http_origin(request.header("origin")) {
        return Err(HttpResponse::json(
            403,
            rpc_error(serde_json::Value::Null, -32000, "Forbidden origin"),
        ));
    }
    authorize(options, request)
}
fn authorize(options: &McpHttpOptions, request: &HttpRequest) -> Result<(), HttpResponse> {
    if let Some(auth_token) = options.auth_token.as_deref() {
        let authorization = request.header("authorization").unwrap_or("");
        if authorization.strip_prefix("Bearer ") != Some(auth_token) {
            return Err(HttpResponse {
                status: 401,
                payload: rpc_error(serde_json::Value::Null, -32000, "Unauthorized"),
                headers: vec![("WWW-Authenticate".to_string(), "Bearer".to_string())],
            });
        }
    }
    Ok(())
}
