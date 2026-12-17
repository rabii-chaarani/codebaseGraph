use super::*;
pub(super) fn decode(
    body: &[u8],
    output: &mut impl Write,
) -> Result<Option<serde_json::Value>, String> {
    parse_mcp_payload(body).map(Some).or_else(|error| {
        log_mcp_stdio_parse_error(&error);
        write_mcp_message(
            output,
            &rpc_error(
                serde_json::Value::Null,
                -32700,
                &format!("Invalid JSON-RPC payload: {error}"),
            ),
        )?;
        Ok(None)
    })
}
pub(super) fn invalid_length(output: &mut impl Write) -> Result<(), String> {
    write_mcp_message(
        output,
        &rpc_error(
            serde_json::Value::Null,
            -32700,
            "Invalid JSON-RPC payload: Content-Length must be an integer",
        ),
    )
}
