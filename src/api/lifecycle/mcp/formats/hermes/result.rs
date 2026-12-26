use super::*;
pub(super) fn unchanged(
    existing_text: &str,
    entry: serde_json::Value,
    previous: Option<String>,
) -> RenderedNativeConfig {
    RenderedNativeConfig {
        text: existing_text.to_string(),
        action: "unchanged".to_string(),
        entry,
        patch: json!(previous.unwrap_or_default()),
        payload: json!(existing_text),
        legacy_cleanup: json!({"action": "unchanged", "requested": []}),
    }
}
pub(super) fn changed(
    text: String,
    action: &str,
    entry: serde_json::Value,
    patch: String,
) -> RenderedNativeConfig {
    RenderedNativeConfig {
        text,
        action: action.to_string(),
        entry,
        patch: json!(patch),
        payload: json!(patch),
        legacy_cleanup: json!({"action": "unchanged", "requested": []}),
    }
}
