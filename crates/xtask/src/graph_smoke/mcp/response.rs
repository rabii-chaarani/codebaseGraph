use super::Value;
pub(super) fn check(id: &Value, message: &Value, seen_ids: &mut Vec<Value>) -> Result<(), String> {
    let object = message.as_object().expect("validated JSON-RPC envelope");
    if object.contains_key("method") || object.contains_key("params") {
        return Err(format!(
            "MCP stdio smoke response {id} contains request fields: {message}"
        ));
    }
    if !(id.is_number() || id.is_string()) {
        return Err(format!(
            "MCP stdio smoke response id is not a string or number: {id}"
        ));
    }
    if seen_ids.contains(id) {
        return Err(format!(
            "MCP stdio smoke received duplicate response id {id}"
        ));
    }
    seen_ids.push(id.clone());
    if object.contains_key("error") {
        return Err(format!(
            "MCP stdio smoke response {id} contains an error: {message}"
        ));
    }
    let Some(result) = object.get("result").and_then(Value::as_object) else {
        return Err(format!(
            "MCP stdio smoke response {id} has no object result: {message}"
        ));
    };
    super::result::check(id, message, result)
}
