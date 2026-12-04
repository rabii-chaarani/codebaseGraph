use crate::api::contracts::RepositoryLifecycleRequest;
use crate::api::lifecycle::daemon::stop_managed_daemon;
use crate::api::lifecycle::hooks::remove_all_agent_hooks_for_uninstall;
use crate::api::lifecycle::instructions::uninstall_instruction_blocks;
use crate::api::lifecycle::repository_mcp::{uninstall_mcp_clients, uninstall_server_name};
use crate::api::lifecycle::state::{remove_partial_state_tree, GraphStatePaths};
use serde_json::json;
use std::path::Path;

pub(super) fn uninstall_payload_for_request(
    request: &RepositoryLifecycleRequest,
    repo_root: &Path,
) -> Result<serde_json::Value, String> {
    let repo_root = repo_root.to_path_buf();
    let paths = GraphStatePaths::derive(&repo_root);
    let config_path = request
        .repo
        .config_path
        .clone()
        .unwrap_or_else(|| paths.config_path.clone());
    let mcp_client = request
        .mcp_client
        .clone()
        .unwrap_or_else(|| "all".to_string());
    // Hook ownership is repository-scoped and independent from MCP
    // registration filtering. Uninstall every recorded managed hook client;
    // for legacy configs without ownership metadata, inspect all supported
    // hook files and remove only our stable managed handlers.
    let agent_hooks =
        remove_all_agent_hooks_for_uninstall(&repo_root, &config_path, request.dry_run)?;
    let server_name = uninstall_server_name(&repo_root, &config_path)?;
    uninstall_mcp_clients(
        &mcp_client,
        request.mcp_config_path.as_deref(),
        &repo_root,
        &config_path,
        &server_name,
        true,
    )?;
    let daemon = if config_path.exists() {
        Some(stop_managed_daemon(&config_path, true, request.dry_run)?)
    } else {
        None
    };
    let state = uninstall_state_dir(&repo_root, &paths.state_dir, request.dry_run)?;
    let instructions = uninstall_instruction_blocks(&repo_root, request.dry_run)?;
    let mcp_clients = uninstall_mcp_clients(
        &mcp_client,
        request.mcp_config_path.as_deref(),
        &repo_root,
        &config_path,
        &server_name,
        request.dry_run,
    )?;

    Ok(json!({
        "ok": true,
        "repo_root": repo_root,
        "config_path": config_path,
        "server_name": server_name,
        "dry_run": request.dry_run,
        "state": state,
        "instructions": instructions,
        "mcp_clients": mcp_clients,
        "agent_hooks": agent_hooks,
        "daemon": daemon,
    }))
}

fn uninstall_state_dir(
    repo_root: &Path,
    path: &Path,
    dry_run: bool,
) -> Result<serde_json::Value, String> {
    if !path.exists() {
        return Ok(json!({"action": "unchanged", "path": path}));
    }
    if !dry_run {
        remove_partial_state_tree(repo_root, path).map_err(|error| {
            format!(
                "failed to remove state directory {}: {error}",
                path.display()
            )
        })?;
    }
    Ok(json!({"action": if dry_run { "dry_run" } else { "removed" }, "path": path}))
}
