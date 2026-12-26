use super::*;
pub(super) fn parameters(message: &Value) -> (&str, Value) {
    let params = &message["params"];
    let tool_name = params
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let arguments = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    (tool_name, arguments)
}
pub(super) fn call_tool<G>(
    tool_name: &str,
    arguments: &Value,
    dispatch: &mut G,
) -> Result<Value, TransportError>
where
    G: FnMut(&str, &Value) -> Result<TransportPayload, TransportError>,
{
    let tool = tools::definition(tools::lookup(tool_name)?);
    let payload = dispatch(tool.identifier, arguments)?;
    let include_structured = arguments
        .get("include_structured_content")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let mut result = json!({
        "content": [{"type": "text", "text": payload.text}],
        "isError": false,
    });
    if include_structured {
        result["structuredContent"] = payload.structured;
    }
    if matches!(tool.access, ToolAccess::Write) {
        result["annotations"] = json!({"writeOperation": true});
    }
    Ok(result)
}
