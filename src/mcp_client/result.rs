use super::*;
pub(super) fn decode(response: McpHttpResponse) -> Result<Value, String> {
    if response.status / 100 != 2 {
        return Err(format!(
            "managed MCP tool call returned HTTP {}",
            response.status
        ));
    }
    let result = response
        .payload
        .get("result")
        .cloned()
        .unwrap_or(response.payload);
    if result.get("isError").and_then(Value::as_bool) == Some(true) {
        return Err(message(&result));
    }
    Ok(result)
}
fn message(result: &Value) -> String {
    let message = result
        .pointer("/structuredContent/error/message")
        .and_then(Value::as_str)
        .or_else(|| result.pointer("/content/0/text").and_then(Value::as_str))
        .unwrap_or("managed MCP tool returned an error")
        .to_string();
    let retryable = result
        .pointer("/structuredContent/error/retryable")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if retryable {
        format!("retryable MCP error: {message}")
    } else {
        message
    }
}
