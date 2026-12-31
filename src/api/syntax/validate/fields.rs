use super::*;
pub(super) fn valid(key: &str, v: &Value, s: &Value) -> bool {
    match key {
        "output_format" => return matches!(v.as_str(), Some("block" | "json")),
        "include_structured_content" => return v.is_boolean(),
        _ => (),
    }
    if s["enum"]
        .as_array()
        .is_some_and(|options| !options.contains(v))
    {
        return false;
    }
    match s["type"].as_str() {
        Some("string") => v.as_str().is_some_and(|t| !t.trim().is_empty()),
        Some("integer") => v.as_u64().is_some_and(|n| {
            n >= s["minimum"].as_u64().unwrap_or(0)
                && n <= s["maximum"].as_u64().unwrap_or(usize::MAX as u64)
        }),
        Some("object") => v.is_object(),
        _ => false,
    }
}
