use super::*;
pub(in crate::api::lifecycle::mcp::formats) fn remove_hermes_config(
    existing: Option<&str>,
    server_name: &str,
) -> Result<RemovedNativeConfig, String> {
    let Some(existing) = existing else {
        return Ok(empty());
    };
    let (mut managed, _) = parse_hermes_endpoint_entries(existing)?;
    let previous = managed.remove(server_name);
    let text = if previous.is_some() {
        edit::replace(existing, &managed)
    } else {
        existing.to_string()
    };
    Ok(RemovedNativeConfig {
        text,
        action: if previous.is_some() {
            "removed"
        } else {
            "unchanged"
        }
        .into(),
        previous: edit::previous(previous),
        payload: json!(existing),
    })
}
fn empty() -> RemovedNativeConfig {
    RemovedNativeConfig {
        text: String::new(),
        action: "unchanged".to_string(),
        previous: serde_json::Value::Null,
        payload: json!(""),
    }
}
