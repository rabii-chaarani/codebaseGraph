use super::*;
pub(super) fn parse(result: &Value) -> Result<(&str, Vec<String>, u64), Value> {
    let descriptor = result
        .get("descriptor")
        .ok_or_else(|| verification_error("install response did not contain a descriptor"))?;
    let command = descriptor
        .get("command")
        .and_then(Value::as_str)
        .ok_or_else(|| verification_error("installed descriptor did not contain a command"))?;
    let args = descriptor
        .get("args")
        .and_then(Value::as_array)
        .ok_or_else(|| verification_error("installed descriptor did not contain an args array"))?
        .iter()
        .map(|value| value.as_str().map(str::to_owned))
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| verification_error("installed descriptor args were not strings"))?;
    let timeout = descriptor
        .get("timeout")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(60);
    Ok((command, args, timeout))
}
