use super::action::reported;
use super::*;
pub fn remove_mcp_server(
    server_name: &str,
    options: &McpClientRemovalOptions,
) -> Result<serde_json::Value, String> {
    let target = &options.target;
    if target.locality == McpTargetLocality::Manual {
        return Ok(manual(target, server_name));
    }
    let path = file(target)?;
    let existing = read_optional_text(path)?;
    let removed = remove_client_config(
        adapter_id(&target.client, &target.scope),
        existing.as_deref(),
        server_name,
    )?;
    if removed.action == "removed" && !options.dry_run {
        write_text_atomic(path, &removed.text)?;
    }
    let action = reported(&removed.action, options.dry_run);
    Ok(json!({
        "action": action,
        "client": target.client,
        "scope": target.scope,
        "server_name": server_name,
        "path": path.to_string_lossy(),
        "target_locality": target.locality.as_str(),
        "previous": removed.previous,
        "payload": removed.payload,
    }))
}
fn manual(target: &ResolvedMcpTarget, server_name: &str) -> serde_json::Value {
    json!({
        "action": "skipped",
        "reason": "manual_metadata",
        "client": target.client,
        "scope": target.scope,
        "server_name": server_name,
        "path": serde_json::Value::Null,
        "target_locality": target.locality.as_str(),
        "payload": manual_legacy_cleanup_payload(&target.client, &[server_name.to_string()]),
    })
}
