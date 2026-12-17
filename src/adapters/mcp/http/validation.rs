use super::*;
pub(super) fn validate_mcp_http_request(
    options: &McpHttpOptions,
    request: &HttpRequest,
) -> Result<serde_json::Value, HttpResponse> {
    access::check(options, request)?;
    protocol(request)?;
    parse(request)
}
fn protocol(request: &HttpRequest) -> Result<(), HttpResponse> {
    if let Some(protocol) = request.header("mcp-protocol-version") {
        if !is_supported_protocol_version(protocol) {
            return Err(HttpResponse::json(
                400,
                json!({
                    "jsonrpc": "2.0",
                    "id": null,
                    "error": {
                        "code": -32602,
                        "message": "Unsupported MCP protocol version",
                        "data": {
                            "supported": ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"],
                            "requested": protocol,
                        },
                    },
                }),
            ));
        }
    }
    Ok(())
}
fn parse(request: &HttpRequest) -> Result<serde_json::Value, HttpResponse> {
    if request.body_too_large {
        return Err(HttpResponse::json(
            413,
            json!({
                "jsonrpc": "2.0",
                "id": null,
                "error": {
                    "code": -32000,
                    "message": "MCP request body is too large",
                    "data": {"max_bytes": MAX_HTTP_BODY_BYTES},
                },
            }),
        ));
    }
    parse_mcp_payload(&request.body).map_err(|error| {
        HttpResponse::json(
            400,
            rpc_error(
                serde_json::Value::Null,
                -32700,
                &format!("Invalid JSON-RPC payload: {error}"),
            ),
        )
    })
}
