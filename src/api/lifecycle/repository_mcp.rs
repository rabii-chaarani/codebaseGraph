use crate::api::contracts::{McpInstallRequest, McpTransport};
use crate::api::lifecycle::daemon::{attach_daemon_payload, ensure_managed_daemon};
use crate::api::lifecycle::files::{read_json_file, snapshot_file};
use crate::api::lifecycle::mcp::descriptor::build_mcp_descriptor;
use crate::api::lifecycle::mcp::install::install_mcp_endpoint;
use crate::api::lifecycle::mcp::metadata::manual_metadata_client;
use crate::api::lifecycle::mcp::registry::remove_mcp_server;
use crate::api::lifecycle::mcp::target::{resolve_mcp_target, supported_mcp_clients};
use crate::api::lifecycle::mcp::types::{
    McpClientInstallOptions, McpClientRemovalOptions, McpExistingEntryPolicy, McpInstallMode,
    McpServerDescriptor,
};
use crate::api::lifecycle::state::GraphStatePaths;
use crate::api::lifecycle::LifecycleOptions;
use serde_json::json;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub(super) fn snapshot_mcp_registration_files(
    options: &LifecycleOptions,
    paths: &GraphStatePaths,
) -> Result<BTreeMap<PathBuf, Option<Vec<u8>>>, String> {
    if options.skip_mcp_config || options.mcp_client == "none" {
        return Ok(BTreeMap::new());
    }
    let repo_root = paths
        .state_dir
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    let descriptor = build_mcp_descriptor(
        Some("codebase_graph".to_string()),
        Some(paths.config_path.clone()),
        Some(repo_root),
    )?;
    let clients: Vec<&str> = if options.mcp_client == "all" {
        supported_mcp_clients().to_vec()
    } else {
        vec![options.mcp_client.as_str()]
    };
    let scope = if options.mcp_client == "claude-project" {
        "project"
    } else {
        "local"
    };
    let mut snapshots = BTreeMap::new();
    for client in clients {
        let target =
            resolve_mcp_target(client, scope, &descriptor, options.mcp_config_path.clone())?;
        if let Some(path) = target.path {
            snapshots.insert(path.clone(), snapshot_file(&path)?);
        }
    }
    Ok(snapshots)
}

pub(super) fn snapshot_mcp_registration_files_for_request(
    request: &McpInstallRequest,
    descriptor: &McpServerDescriptor,
) -> Result<BTreeMap<PathBuf, Option<Vec<u8>>>, String> {
    if request.client == "all" && request.client_config_path.is_some() {
        return Ok(BTreeMap::new());
    }
    let clients: Vec<&str> = if request.client == "all" {
        supported_mcp_clients().to_vec()
    } else {
        vec![request.client.as_str()]
    };
    let scope = if request.client == "claude-project" {
        "project"
    } else {
        request.scope.as_str()
    };
    let mut snapshots = BTreeMap::new();
    for client in clients {
        let target = resolve_mcp_target(
            client,
            scope,
            descriptor,
            request.client_config_path.clone(),
        )?;
        if let Some(path) = target.path {
            snapshots.insert(path.clone(), snapshot_file(&path)?);
        }
    }
    Ok(snapshots)
}

pub(super) fn setup_mcp_config(
    options: &LifecycleOptions,
    paths: &GraphStatePaths,
    dry_run: bool,
) -> Result<serde_json::Value, String> {
    let descriptor = build_mcp_descriptor(
        Some("codebase_graph".to_string()),
        Some(paths.config_path.clone()),
        Some(
            paths
                .state_dir
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_else(|| PathBuf::from(".")),
        ),
    )?;
    let hooks_require_daemon =
        !crate::agent_hooks::resolve_agent_hook_clients(&options.agent_hooks, &options.mcp_client)?
            .is_empty();
    if options.skip_mcp_config || options.mcp_client == "none" {
        let daemon = if hooks_require_daemon {
            Some(ensure_managed_daemon(
                &paths.config_path,
                options.mcp_daemon_port,
                dry_run,
            )?)
        } else {
            None
        };
        return Ok(attach_daemon_payload(
            json!({
                "action": "skipped",
                "client": options.mcp_client,
                "scope": "local",
                "server_name": descriptor.name,
                "method": serde_json::Value::Null,
                "path": serde_json::Value::Null,
                "command": serde_json::Value::Null,
                "descriptor": descriptor.as_json(),
                "entry": descriptor.stdio_entry(false, true),
            }),
            daemon,
        ));
    }

    let transport = options.mcp_transport.resolved();
    let endpoint = descriptor.endpoint(transport)?;
    let install_options = McpClientInstallOptions {
        client: options.mcp_client.clone(),
        scope: if options.mcp_client == "claude-project" {
            "project".to_string()
        } else {
            "local".to_string()
        },
        client_config_path: options.mcp_config_path.clone(),
        dry_run,
        install_method: McpInstallMode::Auto,
        existing_entry_policy: McpExistingEntryPolicy::Replace,
        legacy_server_names: Vec::new(),
    };
    let mut preflight = install_options.clone();
    preflight.dry_run = true;
    let preflight_result = install_mcp_endpoint(&descriptor, &endpoint, &preflight)?;
    let needs_local_daemon = transport == McpTransport::HttpDaemon
        && (options.mcp_client == "all" || !manual_metadata_client(&options.mcp_client));
    let daemon = if needs_local_daemon || hooks_require_daemon {
        Some(ensure_managed_daemon(
            &paths.config_path,
            options.mcp_daemon_port,
            dry_run,
        )?)
    } else {
        None
    };
    let result = if dry_run {
        preflight_result
    } else {
        install_mcp_endpoint(&descriptor, &endpoint, &install_options)?
    };
    Ok(attach_daemon_payload(result, daemon))
}

pub(super) fn uninstall_server_name(
    repo_root: &Path,
    config_path: &Path,
) -> Result<String, String> {
    if config_path.exists() {
        let config = read_json_file(config_path)?;
        if let Some(name) = config
            .pointer("/mcp/server_name")
            .and_then(serde_json::Value::as_str)
            .filter(|value| !value.trim().is_empty())
        {
            return Ok(name.to_string());
        }
    }
    Ok(build_mcp_descriptor(
        None,
        Some(config_path.to_path_buf()),
        Some(repo_root.to_path_buf()),
    )?
    .name)
}

pub(super) fn uninstall_mcp_clients(
    mcp_client: &str,
    client_config_path: Option<&Path>,
    repo_root: &Path,
    config_path: &Path,
    server_name: &str,
    dry_run: bool,
) -> Result<Vec<serde_json::Value>, String> {
    let clients = if mcp_client == "all" {
        supported_mcp_clients()
            .iter()
            .copied()
            .map(str::to_string)
            .collect::<Vec<_>>()
    } else {
        vec![mcp_client.to_string()]
    };

    clients
        .into_iter()
        .map(|client| {
            uninstall_mcp_client(
                &client,
                client_config_path,
                repo_root,
                config_path,
                server_name,
                dry_run,
            )
        })
        .collect()
}

fn uninstall_mcp_client(
    client: &str,
    client_config_path: Option<&Path>,
    repo_root: &Path,
    config_path: &Path,
    server_name: &str,
    dry_run: bool,
) -> Result<serde_json::Value, String> {
    if matches!(client, "copilot-studio" | "microsoft-copilot") {
        return Ok(json!({
            "action": "skipped",
            "reason": "manual_metadata",
            "client": client,
            "server_name": server_name,
        }));
    }

    let scope = if client == "claude-project" {
        "project"
    } else {
        "local"
    };
    let descriptor = build_mcp_descriptor(
        Some(server_name.to_string()),
        Some(config_path.to_path_buf()),
        Some(repo_root.to_path_buf()),
    )?;
    let target = resolve_mcp_target(
        client,
        scope,
        &descriptor,
        client_config_path.map(Path::to_path_buf),
    )?;
    remove_mcp_server(server_name, &McpClientRemovalOptions { target, dry_run })
}
