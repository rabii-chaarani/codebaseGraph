use super::Span;

pub(super) fn recognize_manifest(bytes: &[u8]) -> Result<(String, Span), ()> {
    let text = std::str::from_utf8(bytes).map_err(|_| ())?;
    let prefix = "{\n  \".\": \"";
    let suffix = "\"\n}\n";
    let value = text
        .strip_prefix(prefix)
        .and_then(|rest| rest.strip_suffix(suffix))
        .ok_or(())?;
    if value.is_empty() || value.contains(['\\', '"']) {
        return Err(());
    }
    let parsed: serde_json::Value = serde_json::from_slice(bytes).map_err(|_| ())?;
    let object = parsed.as_object().ok_or(())?;
    if object.len() != 1 || object.get(".").and_then(serde_json::Value::as_str) != Some(value) {
        return Err(());
    }
    Ok((
        value.to_string(),
        Span {
            start: prefix.len(),
            end: prefix.len() + value.len(),
        },
    ))
}
