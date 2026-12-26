use super::*;
pub(super) fn apply_legacy_cleanup(
    adapter: &str,
    text: &str,
    server_name: &str,
    legacy_server_names: &[String],
) -> Result<serde_json::Value, String> {
    let mut current = text.to_string();
    let mut removed = Vec::new();
    for legacy_name in legacy_server_names {
        if legacy_name == server_name {
            continue;
        }
        let removed_config = remove_client_config(adapter, Some(&current), legacy_name)?;
        if removed_config.action == "removed" {
            removed.push(legacy_name.clone());
            current = removed_config.text;
        }
    }
    Ok(json!({
        "action": if removed.is_empty() { "unchanged" } else { "removed" },
        "requested": legacy_server_names,
        "removed": removed,
        "text": current,
    }))
}
