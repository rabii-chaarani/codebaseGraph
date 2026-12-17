use super::*;
pub(super) fn http_json_entry(
    adapter: &str,
    url: &str,
    headers: &BTreeMap<String, String>,
) -> serde_json::Value {
    let mut entry = serde_json::Map::new();
    match adapter {
        "lmstudio" => {}
        "openclaw" => {
            entry.insert("transport".to_string(), json!("streamable-http"));
        }
        _ => {
            entry.insert("type".to_string(), json!("http"));
        }
    }
    entry.insert("url".to_string(), json!(url));
    if !headers.is_empty() {
        entry.insert("headers".to_string(), json!(headers));
    }
    serde_json::Value::Object(entry)
}

pub(super) fn unchanged(
    existing: Option<&str>,
    entry: serde_json::Value,
    payload: serde_json::Value,
) -> RenderedNativeConfig {
    RenderedNativeConfig {
        text: existing.unwrap_or_default().to_string(),
        action: "unchanged".to_string(),
        entry,
        patch: json!({}),
        payload,
        legacy_cleanup: json!({"action": "unchanged", "requested": []}),
    }
}
