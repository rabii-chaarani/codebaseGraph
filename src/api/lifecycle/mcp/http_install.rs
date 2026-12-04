use crate::api::lifecycle::files::{
    read_optional_text, restore_file, snapshot_file, write_text_atomic,
};
use crate::api::lifecycle::mcp::formats::render_client_http_config;
use crate::api::lifecycle::mcp::metadata::manual_legacy_cleanup_payload;
use crate::api::lifecycle::mcp::target::{adapter_id, resolve_mcp_target, supported_mcp_clients};
use crate::api::lifecycle::mcp::types::{
    McpClientInstallOptions, McpEndpointDescriptor, McpServerDescriptor, McpTargetLocality,
};
use serde_json::json;
use std::collections::BTreeMap;
use std::path::PathBuf;

pub(super) fn install_mcp_http_endpoint(
    descriptor: &McpServerDescriptor,
    endpoint: &McpEndpointDescriptor,
    options: &McpClientInstallOptions,
) -> Result<serde_json::Value, String> {
    let client = options.client.trim().to_ascii_lowercase();
    let scope = options.scope.trim().to_ascii_lowercase();
    if client != "all" && !supported_mcp_clients().contains(&client.as_str()) {
        return Err(format!("unsupported MCP client: {client}"));
    }
    if !matches!(scope.as_str(), "local" | "user" | "project") {
        return Err("MCP install scope must be local, user, or project".to_string());
    }
    if client != "all" {
        return install_mcp_http_client_configuration(
            &client, &scope, descriptor, endpoint, options,
        );
    }

    let clients = supported_mcp_clients();
    for candidate in clients {
        let mut preflight = options.clone();
        preflight.client = (*candidate).to_string();
        preflight.dry_run = true;
        install_mcp_http_client_configuration(candidate, &scope, descriptor, endpoint, &preflight)?;
    }
    if options.dry_run {
        let results = clients
            .iter()
            .map(|client| {
                let mut child = options.clone();
                child.client = (*client).to_string();
                install_mcp_http_client_configuration(client, &scope, descriptor, endpoint, &child)
            })
            .collect::<Result<Vec<_>, _>>()?;
        return Ok(json!({"results": results}));
    }

    let mut snapshots = BTreeMap::<PathBuf, Option<Vec<u8>>>::new();
    for candidate in clients {
        let target = resolve_mcp_target(candidate, &scope, descriptor, None)?;
        if let Some(path) = target.path {
            snapshots
                .entry(path.clone())
                .or_insert(snapshot_file(&path)?);
        }
    }
    let mut results = Vec::new();
    for candidate in clients {
        let mut child = options.clone();
        child.client = (*candidate).to_string();
        match install_mcp_http_client_configuration(candidate, &scope, descriptor, endpoint, &child)
        {
            Ok(result) => results.push(result),
            Err(error) => {
                for (path, previous) in &snapshots {
                    let _ = restore_file(path, previous.as_deref());
                }
                return Err(format!(
                    "HTTP MCP registration failed for {candidate}; all prior file changes were rolled back: {error}"
                ));
            }
        }
    }
    Ok(json!({"results": results}))
}

fn install_mcp_http_client_configuration(
    client: &str,
    scope: &str,
    descriptor: &McpServerDescriptor,
    endpoint: &McpEndpointDescriptor,
    options: &McpClientInstallOptions,
) -> Result<serde_json::Value, String> {
    let target = resolve_mcp_target(
        client,
        scope,
        descriptor,
        options.client_config_path.clone(),
    )?;
    if target.locality == McpTargetLocality::Manual {
        return Ok(json!({
            "action": "manual_remote_required",
            "client": client,
            "scope": target.scope,
            "server_name": descriptor.name,
            "method": "manual_metadata",
            "path": serde_json::Value::Null,
            "command": serde_json::Value::Null,
            "descriptor": {
                "name": descriptor.name,
                "transport": "remote_https",
                "repo_root": descriptor.repo_root,
                "tool_policy": descriptor.tool_policy,
            },
            "entry": serde_json::Value::Null,
            "payload": {
                "public_https_required": true,
                "loopback_registered": false,
                "tunnel_provisioned": false,
                "instructions": "Deploy codebase-graph behind a publicly reachable HTTPS endpoint and register that URL manually."
            },
            "target_locality": target.locality.as_str(),
            "legacy_cleanup": manual_legacy_cleanup_payload(client, &options.legacy_server_names),
        }));
    }
    if client == "claude"
        && target.path.as_ref().is_some_and(|path| {
            path.file_name().and_then(|name| name.to_str()) == Some("claude_desktop_config.json")
        })
    {
        return Err(
            "Claude Desktop does not accept the managed loopback HTTP registration; use --mcp-transport stdio explicitly or target Claude Code"
                .to_string(),
        );
    }
    let path = target.path.clone().ok_or_else(|| {
        format!(
            "no file-backed MCP config target is available for {}",
            target.client
        )
    })?;
    let existing = read_optional_text(&path)?;
    let adapter = adapter_id(&target.client, &target.scope);
    let rendered = render_client_http_config(
        adapter,
        existing.as_deref(),
        descriptor,
        endpoint,
        &options.legacy_server_names,
    )?;
    if !options.dry_run && rendered.action != "unchanged" {
        write_text_atomic(&path, &rendered.text)?;
    }
    Ok(json!({
        "action": if options.dry_run { "dry_run" } else { rendered.action.as_str() },
        "client": target.client,
        "scope": target.scope,
        "server_name": descriptor.name,
        "method": "file_adapter",
        "path": path,
        "command": serde_json::Value::Null,
        "descriptor": endpoint_json(descriptor, endpoint),
        "entry": rendered.entry,
        "patch": rendered.patch,
        "payload": rendered.payload,
        "target_locality": target.locality.as_str(),
        "legacy_cleanup": rendered.legacy_cleanup,
        "restart_required": rendered.action == "updated",
        "restart_instructions": if rendered.action == "updated" {
            Some(format!("Restart {} so any existing host-owned stdio process is released.", target.client))
        } else {
            None
        },
    }))
}

fn endpoint_json(
    descriptor: &McpServerDescriptor,
    endpoint: &McpEndpointDescriptor,
) -> serde_json::Value {
    match endpoint {
        McpEndpointDescriptor::Stdio { .. } => descriptor.as_json(),
        McpEndpointDescriptor::StreamableHttp { url, headers } => json!({
            "name": descriptor.name,
            "transport": "streamable_http",
            "url": url,
            "headers": headers,
            "repo_root": descriptor.repo_root,
            "setup_config_path": descriptor.setup_config_path,
            "tool_policy": descriptor.tool_policy,
        }),
    }
}
