use super::*;
pub(super) fn map_error_to_transport(tool_name: &str, error: &ApiError) -> serde_json::Value {
    json!({
        "error": {
            "tool": tool_name,
            "type": "ValueError",
            "code": error.code,
            "message": error.message,
            "details": error.details,
            "retryable": error.retryable,
        }
    })
}

pub(in crate::adapters) fn mcp_tool_error_result(
    tool_name: &str,
    arguments: &serde_json::Value,
    error: &ApiError,
) -> Result<serde_json::Value, String> {
    let output_format = parse_output_format(arguments).map_err(|error| error.message)?;
    let include_structured = arguments
        .get("include_structured_content")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    let payload = map_error_to_transport(tool_name, error);
    let text = if output_format == OutputFormat::Typed {
        serde_json::to_string(&payload).map_err(|error| error.to_string())?
    } else {
        serialize_error_block(&payload)
    };
    let mut result = json!({
        "content": [{"type": "text", "text": text}],
        "isError": true,
    });
    if include_structured {
        result["structuredContent"] = payload;
    }
    Ok(result)
}
