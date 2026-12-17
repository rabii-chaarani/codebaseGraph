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

mod client;
mod endpoint;
mod file;
mod manual;
mod result;
use crate::api::lifecycle::mcp::types::ResolvedMcpTarget;
use client::install_mcp_http_client_configuration;
use endpoint::endpoint_json;

#[cfg(test)]
#[test]
fn desktop_rejects_http_target() {
    let t = ResolvedMcpTarget {
        client: "claude".into(),
        scope: "user".into(),
        locality: McpTargetLocality::Shared,
        path: Some("claude_desktop_config.json".into()),
    };
    assert!(file::path("claude", &t).is_err());
}
