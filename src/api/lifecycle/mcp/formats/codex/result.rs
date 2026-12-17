use super::*;
pub(super) fn unchanged(
    existing_text: &str,
    entry: serde_json::Value,
    block: &str,
) -> RenderedNativeConfig {
    RenderedNativeConfig {
        text: existing_text.to_string(),
        action: "unchanged".to_string(),
        entry,
        patch: json!(block),
        payload: json!(existing_text),
        legacy_cleanup: json!({"action": "unchanged", "requested": []}),
    }
}
pub(super) fn changed(
    text: String,
    action: String,
    entry: serde_json::Value,
    patch: String,
) -> RenderedNativeConfig {
    RenderedNativeConfig {
        text,
        action,
        entry,
        patch: json!(patch),
        payload: json!(patch),
        legacy_cleanup: json!({"action": "unchanged", "requested": []}),
    }
}
