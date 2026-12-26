use super::Value;
pub(super) fn verify(payload: &Value) -> Result<(), String> {
    let method = payload
        .get("method")
        .and_then(Value::as_str)
        .ok_or("dry-run MCP install did not report method")?;
    if method != "file_adapter" {
        return Err(format!(
            "dry-run MCP install expected method=file_adapter, got {method}"
        ));
    }
    let locality = payload
        .get("target_locality")
        .and_then(Value::as_str)
        .ok_or("dry-run MCP install did not report target_locality")?;
    if locality != "repository_local" {
        return Err(format!(
            "dry-run MCP install expected repository_local locality, got {locality}"
        ));
    }
    Ok(())
}
