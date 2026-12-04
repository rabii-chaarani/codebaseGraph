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

fn configured_agent_hook_clients(
    config_path: &Path,
) -> Result<Vec<crate::agent_hooks::AgentHookClient>, String> {
    if !config_path.exists() {
        return Ok(Vec::new());
    }
    let payload = read_json_file(config_path)?;
    let Some(installed) = payload
        .get("agent_hooks")
        .and_then(|value| value.get("installed_clients"))
        .and_then(serde_json::Value::as_array)
    else {
        return Ok(Vec::new());
    };
    let mut clients = Vec::new();
    for value in installed.iter().filter_map(serde_json::Value::as_str) {
        if let Ok(mut resolved) = crate::agent_hooks::resolve_agent_hook_clients(value, "none") {
            if let Some(client) = resolved.pop() {
                if !clients.contains(&client) {
                    clients.push(client);
                }
            }
        }
    }
    Ok(clients)
}

pub(super) fn persist_agent_hooks_config(
    config_path: &Path,
    selection: &str,
    mcp_client: &str,
    union_existing: bool,
) -> Result<(), String> {
    if !config_path.exists() {
        return Ok(());
    }
    let mut payload = read_json_file(config_path)?;
    let mut clients = match selection {
        "none" => Vec::new(),
        "all" => vec!["codex", "claude", "github-copilot"],
        "codex" => vec!["codex"],
        "claude" => vec!["claude"],
        "github-copilot" => vec!["github-copilot"],
        "auto" => match mcp_client {
            "codex" => vec!["codex"],
            "claude" | "claude-project" => vec!["claude"],
            "github-copilot" => vec!["github-copilot"],
            "all" => vec!["codex", "claude", "github-copilot"],
            _ => Vec::new(),
        },
        _ => Vec::new(),
    };
    if union_existing {
        if let Some(existing) = payload
            .get("agent_hooks")
            .and_then(|value| value.get("installed_clients"))
            .and_then(serde_json::Value::as_array)
        {
            for client in existing.iter().filter_map(serde_json::Value::as_str) {
                if !clients.contains(&client) {
                    clients.push(client);
                }
            }
            clients.sort_unstable();
        }
    }
    payload["agent_hooks"] = json!({
        "format_version": 1,
        "policy": "advisory",
        "installed_clients": clients,
    });
    write_json_atomically(config_path, &payload).map_err(|error| {
        format!(
            "failed to persist agent-hook ownership in {}: {error}",
            config_path.display()
        )
    })
}

pub(super) fn snapshot_agent_hook_files(
    options: &LifecycleOptions,
    repo_root: &Path,
) -> Result<BTreeMap<PathBuf, Option<Vec<u8>>>, String> {
    let mut clients =
        crate::agent_hooks::resolve_agent_hook_clients(&options.agent_hooks, &options.mcp_client)?;
    let config_path = repo_root.join(".codebaseGraph/config.json");
    for client in configured_agent_hook_clients(&config_path)? {
        if !clients.contains(&client) {
            clients.push(client);
        }
    }
    let mut snapshots = BTreeMap::new();
    for client in clients {
        let path = crate::agent_hooks::hook_target_path(repo_root, client);
        snapshots.insert(path.clone(), snapshot_file(&path)?);
    }
    Ok(snapshots)
}

pub(super) fn snapshot_agent_hook_files_for_selection(
    selection: &str,
    mcp_client: &str,
    repo_root: &Path,
) -> Result<BTreeMap<PathBuf, Option<Vec<u8>>>, String> {
    let clients = crate::agent_hooks::resolve_agent_hook_clients(selection, mcp_client)?;
    let mut snapshots = BTreeMap::new();
    for client in clients {
        let path = crate::agent_hooks::hook_target_path(repo_root, client);
        snapshots.insert(path.clone(), snapshot_file(&path)?);
    }
    Ok(snapshots)
}

pub(super) fn preserve_agent_hooks_config(
    config_path: &Path,
    previous: Option<&[u8]>,
) -> Result<(), String> {
    let Some(previous) = previous else {
        return Ok(());
    };
    let previous = serde_json::from_slice::<serde_json::Value>(previous).map_err(|error| {
        format!(
            "failed to decode previous setup config {} while preserving agent hooks: {error}",
            config_path.display()
        )
    })?;
    let Some(agent_hooks) = previous.get("agent_hooks") else {
        return Ok(());
    };
    let mut current = read_json_file(config_path)?;
    current["agent_hooks"] = agent_hooks.clone();
    write_json_atomically(config_path, &current).map_err(|error| {
        format!(
            "failed to preserve agent-hook ownership in {}: {error}",
            config_path.display()
        )
    })
}

pub(super) fn remove_all_agent_hooks_for_uninstall(
    repo_root: &Path,
    config_path: &Path,
    dry_run: bool,
) -> Result<serde_json::Value, String> {
    if !config_path.exists() {
        return Ok(json!({
            "action": "not_applicable",
            "selection": "all",
            "clients": [],
            "reason": "repository setup config is unavailable",
        }));
    }
    let payload = read_json_file(config_path)?;
    let clients = if payload
        .get("agent_hooks")
        .and_then(|value| value.get("installed_clients"))
        .and_then(serde_json::Value::as_array)
        .is_some()
    {
        configured_agent_hook_clients(config_path)?
    } else {
        crate::agent_hooks::resolve_agent_hook_clients("all", "all")?
    };
    if clients.is_empty() {
        return Ok(json!({
            "action": "unchanged",
            "selection": "recorded",
            "clients": [],
            "reason": "no managed agent-hook clients recorded",
        }));
    }
    crate::agent_hooks::remove_agent_hooks(repo_root, config_path, &clients, dry_run)
}
