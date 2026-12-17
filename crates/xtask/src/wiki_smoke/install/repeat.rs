use super::*;
pub(in crate::wiki_smoke) fn verify_repeat(stdout: Vec<u8>) -> Result<(), String> {
    let repeated_stdout = String::from_utf8(stdout).map_err(|error| error.to_string())?;
    let repeated: Value = serde_json::from_str(repeated_stdout.trim()).map_err(|error| {
        format!("repeat MCP install did not return valid JSON: {error}; stdout: {repeated_stdout}")
    })?;
    if repeated.get("action").and_then(Value::as_str) != Some("unchanged")
        || repeated
            .pointer("/verification/ok")
            .and_then(Value::as_bool)
            != Some(true)
    {
        return Err(format!(
            "packaged MCP install was not idempotent: {repeated}"
        ));
    }
    Ok(())
}
