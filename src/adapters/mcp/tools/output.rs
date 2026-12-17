use super::*;
use serde_json::Value;
pub(super) fn success(
    payload: Value,
    output_format: OutputFormat,
    include_structured: bool,
) -> Result<Value, String> {
    let (text, structured) = if output_format == OutputFormat::Typed {
        (
            serde_json::to_string(&payload).map_err(|error| error.to_string())?,
            payload,
        )
    } else {
        let text = payload
            .get("text")
            .and_then(Value::as_str)
            .ok_or_else(|| "block response did not contain text".to_string())?
            .to_string();
        let structured = payload.get("structured").cloned().unwrap_or(Value::Null);
        (text, structured)
    };
    let mut result = json!({
        "content": [{"type": "text", "text": text}],
        "isError": false,
    });
    if include_structured {
        result["structuredContent"] = structured;
    }
    Ok(result)
}
