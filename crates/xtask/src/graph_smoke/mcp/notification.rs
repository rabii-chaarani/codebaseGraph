use super::Value;
pub(super) fn check(message: &Value, index: usize) -> Result<(), String> {
    let object = message.as_object().expect("validated JSON-RPC envelope");
    let valid_params = object
        .get("params")
        .is_none_or(|params| params.is_object() || params.is_array());
    if object
        .get("method")
        .and_then(Value::as_str)
        .is_some_and(|method| !method.is_empty())
        && valid_params
        && !object.contains_key("error")
        && !object.contains_key("result")
    {
        return Ok(());
    }
    Err(format!(
        "MCP stdio smoke stdout line {} is not a valid JSON-RPC notification: {message}",
        index + 1
    ))
}
