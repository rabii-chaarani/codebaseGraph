use super::*;
pub(super) fn canonical(key: &str) -> Map<String, Value> {
    let mut data = empty_metadata();
    data.insert("canonical_key".to_string(), Value::String(key.to_owned()));
    data
}
pub(super) fn summary(table: &str, capture: &Capture, label: &str) -> String {
    if matches!(table, "DocumentationSource" | "DocumentationChunk")
        && !capture.text.trim().is_empty()
    {
        capture.text.trim().to_string()
    } else {
        label.to_string()
    }
}
