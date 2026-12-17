use crate::api::lifecycle::files::{read_json_file, snapshot_file};
use crate::api::lifecycle::mcp::descriptor::build_mcp_descriptor;
use crate::api::lifecycle::state::GraphStatePaths;
use crate::api::lifecycle::LifecycleOptions;
use crate::storage::atomic::write_json_atomically;
use serde_json::json;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Resolve and reconcile the repository-local hook adapters after MCP
/// preflight/registration has succeeded. The hook service owns its own file
/// merge transaction; this layer only maps lifecycle policy to the selected
/// clients and records the result in the operation payload.
pub(super) fn reconcile_agent_hooks_for_mcp_install(
    selection: &str,
    mcp_client: &str,
    repo_root: &Path,
    setup_config_path: Option<&Path>,
    dry_run: bool,
    union_existing: bool,
    server_command: Option<&str>,
) -> Result<serde_json::Value, String> {
    if selection == "none" {
        return Ok(json!({
            "action": "skipped",
            "selection": "none",
            "clients": [],
            "reason": "disabled",
        }));
    }
    let Some(config_path) = setup_config_path else {
        return Ok(json!({
            "action": "not_applicable",
            "selection": selection,
            "clients": [],
            "reason": "repository setup config is unavailable",
        }));
    };
    let clients = crate::agent_hooks::resolve_agent_hook_clients(selection, mcp_client)?;
    if clients.is_empty() {
        if !dry_run && !union_existing && config_path.exists() {
            persist_agent_hooks_config(config_path, selection, mcp_client, false)?;
        }
        return Ok(json!({
            "action": "not_applicable",
            "selection": selection,
            "clients": [],
            "reason": format!("MCP client {mcp_client} has no local agent-hook adapter"),
        }));
    }
    if !config_path.exists() && dry_run {
        return Ok(json!({
            "action": "dry_run",
            "selection": selection,
            "managed_id": crate::agent_hooks::MANAGED_ID,
            "clients": clients
                .iter()
                .map(|client| json!({
                    "client": client.id(),
                    "action": "dry_run",
                    "path": crate::agent_hooks::hook_target_path(repo_root, *client),
                    "trust_required": true,
                }))
                .collect::<Vec<_>>(),
        }));
    }
    let payload = if let Some(server_command) = server_command {
        crate::agent_hooks::reconcile_agent_hooks_with_command(
            repo_root,
            config_path,
            server_command,
            &clients,
            dry_run,
        )?
    } else {
        crate::agent_hooks::reconcile_agent_hooks(repo_root, config_path, &clients, dry_run)?
    };
    if !dry_run && payload.get("action").and_then(serde_json::Value::as_str) != Some("failed") {
        persist_agent_hooks_config(config_path, selection, mcp_client, union_existing)?;
    }
    Ok(payload)
}

pub(super) fn reconcile_agent_hooks_for_lifecycle(
    options: &LifecycleOptions,
    paths: &GraphStatePaths,
    dry_run: bool,
) -> Result<serde_json::Value, String> {
    let repo_root = paths.state_dir.parent().unwrap_or_else(|| Path::new("."));
    let descriptor = build_mcp_descriptor(
        Some("codebase_graph".to_string()),
        Some(paths.config_path.clone()),
        Some(repo_root.to_path_buf()),
    )?;
    if options.agent_hooks == "none" {
        // Explicit `none` is a no-op policy: preserve existing hook files and
        // ownership metadata rather than interpreting an empty desired set as
        // declarative removal.
        return reconcile_agent_hooks_for_mcp_install(
            &options.agent_hooks,
            &options.mcp_client,
            repo_root,
            Some(&paths.config_path),
            dry_run,
            false,
            Some(&descriptor.command),
        );
    }
    // Lifecycle setup/reinstall replaces the desired hook ownership set. Remove
    // previously managed clients that are no longer selected before installing
    // the new set. The caller snapshots all affected hook files so a later
    // failure can restore both sides of this transaction.
    let desired =
        crate::agent_hooks::resolve_agent_hook_clients(&options.agent_hooks, &options.mcp_client)?;
    let previous = configured_agent_hook_clients(&paths.config_path)?;
    let stale = previous
        .iter()
        .copied()
        .filter(|client| !desired.contains(client))
        .collect::<Vec<_>>();
    let removal = if !stale.is_empty() {
        Some(crate::agent_hooks::remove_agent_hooks(
            repo_root,
            &paths.config_path,
            &stale,
            dry_run,
        )?)
    } else {
        None
    };

    let mut payload = reconcile_agent_hooks_for_mcp_install(
        &options.agent_hooks,
        &options.mcp_client,
        repo_root,
        Some(&paths.config_path),
        dry_run,
        false,
        Some(&descriptor.command),
    )?;
    if let Some(removal) = removal {
        if let Some(object) = payload.as_object_mut() {
            object.insert("removed".to_string(), removal);
        }
    }
    Ok(payload)
}

mod persist;
mod selection;
pub(super) use persist::*;
mod recorded;
use recorded::configured_agent_hook_clients;
mod uninstall;
pub(super) use uninstall::remove_all_agent_hooks_for_uninstall;
mod snapshot;
pub(super) use snapshot::*;
mod preserve;
pub(super) use preserve::*;

#[cfg(test)]
#[test]
fn project_alias_is_automatic_only() {
    assert_eq!(selection::installed("auto", "claude-project"), ["claude"]);
    assert!(selection::installed("claude-project", "claude").is_empty());
}
