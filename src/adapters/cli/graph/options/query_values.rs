pub(super) fn parameters(
    args: &[String],
    index: usize,
) -> Result<serde_json::Map<String, serde_json::Value>, String> {
    let value = args
        .get(index + 1)
        .ok_or_else(|| "--parameters requires a JSON object".to_string())?;
    let parsed: serde_json::Value = serde_json::from_str(value)
        .map_err(|error| format!("graph-query --parameters must be a JSON object: {error}"))?;
    parsed
        .as_object()
        .cloned()
        .ok_or_else(|| "graph-query --parameters must be a JSON object".to_string())
}
pub(super) fn limit(args: &[String], index: usize) -> Result<usize, String> {
    let value = args
        .get(index + 1)
        .ok_or_else(|| "--limit requires an integer".to_string())?;
    value
        .parse::<usize>()
        .map_err(|error| format!("--limit must be an integer: {error}"))
}
pub(super) fn json(args: &[String], index: usize) -> Result<bool, String> {
    let value = args
        .get(index + 1)
        .ok_or_else(|| "--output-format requires json or block".to_string())?;
    if value != "json" && value != "block" {
        return Err("--output-format must be json or block".to_string());
    }
    Ok(value == "json")
}
