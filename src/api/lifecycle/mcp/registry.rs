use crate::api::lifecycle::files::{read_optional_text, write_text_atomic};
use crate::api::lifecycle::mcp::formats::{
    inspect_client_endpoint_registration, remove_client_config, rename_client_registration,
};
use crate::api::lifecycle::mcp::metadata::manual_legacy_cleanup_payload;
use crate::api::lifecycle::mcp::target::adapter_id;
use crate::api::lifecycle::mcp::types::{
    McpClientRemovalOptions, McpClientRenameOptions, McpServerRegistration, McpTargetLocality,
    ResolvedMcpTarget,
};
use serde_json::json;

pub fn remove_mcp_server(
    server_name: &str,
    options: &McpClientRemovalOptions,
) -> Result<serde_json::Value, String> {
    let target = &options.target;
    if target.locality == McpTargetLocality::Manual {
        return Ok(json!({
            "action": "skipped",
            "reason": "manual_metadata",
            "client": target.client,
            "scope": target.scope,
            "server_name": server_name,
            "path": serde_json::Value::Null,
            "target_locality": target.locality.as_str(),
            "payload": manual_legacy_cleanup_payload(&target.client, &[server_name.to_string()]),
        }));
    }
    let path = target.path.clone().ok_or_else(|| {
        format!(
            "no file-backed MCP config target is available for {}",
            target.client
        )
    })?;
    let existing = read_optional_text(&path)?;
    let removed = remove_client_config(
        adapter_id(&target.client, &target.scope),
        existing.as_deref(),
        server_name,
    )?;
    if removed.action == "removed" && !options.dry_run {
        write_text_atomic(&path, &removed.text)?;
    }
    let action = if removed.action == "removed" && options.dry_run {
        "dry_run".to_string()
    } else {
        removed.action.clone()
    };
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

pub fn inspect_mcp_server(
    server_name: &str,
    target: &ResolvedMcpTarget,
) -> Result<Option<McpServerRegistration>, String> {
    if target.locality == McpTargetLocality::Manual {
        return Ok(None);
    }
    let path = target.path.as_ref().ok_or_else(|| {
        format!(
            "no file-backed MCP config target is available for {}",
            target.client
        )
    })?;
    let Some(existing) = read_optional_text(path)? else {
        return Ok(None);
    };
    inspect_client_endpoint_registration(
        adapter_id(&target.client, &target.scope),
        &existing,
        server_name,
    )
}

pub fn rename_mcp_server(
    source_name: &str,
    destination_name: &str,
    options: &McpClientRenameOptions,
) -> Result<serde_json::Value, String> {
    let target = &options.target;
    if target.locality == McpTargetLocality::Manual {
        return Err("manual MCP registrations cannot be renamed automatically".to_string());
    }
    if source_name.trim().is_empty() || destination_name.trim().is_empty() {
        return Err("MCP server names must not be empty".to_string());
    }
    if source_name == destination_name {
        return Err("source and destination MCP server names must differ".to_string());
    }
    let path = target.path.clone().ok_or_else(|| {
        format!(
            "no file-backed MCP config target is available for {}",
            target.client
        )
    })?;
    let existing = read_optional_text(&path)?.unwrap_or_default();
    let renamed = rename_client_registration(
        adapter_id(&target.client, &target.scope),
        &existing,
        source_name,
        destination_name,
    )?;
    if renamed.action != "unchanged" && !options.dry_run {
        write_text_atomic(&path, &renamed.text)?;
    }
    Ok(json!({
        "action": if options.dry_run && renamed.action != "unchanged" { "dry_run" } else { renamed.action.as_str() },
        "planned_action": renamed.action,
        "client": target.client,
        "scope": target.scope,
        "path": path.to_string_lossy(),
        "target_locality": target.locality.as_str(),
        "source_name": source_name,
        "destination_name": destination_name,
        "registration": renamed.registration.map(|entry| json!({"command": entry.command, "args": entry.args})),
    }))
}
