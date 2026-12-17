use super::Value;
pub(super) fn parse(
    line: &str,
    index: usize,
    stdout: &str,
    stderr: &[u8],
) -> Result<Value, String> {
    let message: Value = serde_json::from_str(line).map_err(|error| {
            format!(
                "MCP stdio smoke received malformed JSON on stdout line {}: {error}; stdout: {stdout:?}; stderr: {}",
                index + 1,
                String::from_utf8_lossy(stderr)
            )
        })?;
    let Some(object) = message.as_object() else {
        return Err(format!(
            "MCP stdio smoke stdout line {} is not a JSON-RPC object: {message}; stderr: {}",
            index + 1,
            String::from_utf8_lossy(stderr)
        ));
    };
    if object.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
        return Err(format!(
            "MCP stdio smoke stdout line {} is not a JSON-RPC 2.0 message: {message}",
            index + 1
        ));
    }
    Ok(message)
}
