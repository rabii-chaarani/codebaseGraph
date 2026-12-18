use super::*;
use serde_json::Value;

pub(super) fn convert(
    adapter: &str,
    text: &str,
    d: &McpServerDescriptor,
    url: &str,
) -> Result<Option<String>, String> {
    let mut payload: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let path = json_adapter_root_path(adapter);
    let Some(entry) = json_container(&payload, &path)?.and_then(|map| map.get(&d.name)) else {
        return Ok(None);
    };
    let desired = d.stdio_entry(!matches!(adapter, "claude" | "generic"), false);
    if *entry == desired {
        return Ok(None);
    }
    let old = match adapter {
        "lmstudio" => json!({"url":url}),
        "openclaw" => json!({"url":url,"transport":"streamable-http"}),
        _ => json!({"url":url,"type":"http"}),
    };
    if *entry != old {
        return Err(format!("Unrecognized {adapter} entry for {}", d.name));
    }
    json_container_mut(&mut payload, &path)?.insert(d.name.clone(), desired);
    serde_json::to_string_pretty(&payload)
        .map(|s| Some(s + "\n"))
        .map_err(|e| e.to_string())
}
