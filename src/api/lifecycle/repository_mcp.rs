mod capture;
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

mod selection;
mod server;
mod snapshot;
pub(super) use snapshot::*;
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

mod name;
mod remove;
pub(super) use name::uninstall_server_name;
pub(super) use remove::uninstall_mcp_clients;
#[cfg(test)]
#[test]
fn project_scope_overrides_local() {
    assert_eq!(selection::scope("claude-project", "local"), "project");
    assert_eq!(selection::scope("codex", "user"), "user");
}

#[cfg(test)]
#[test]
fn manual_clients_skip_removal() {
    assert!(remove::manual("copilot-studio"));
    assert!(remove::manual("microsoft-copilot"));
    assert!(!remove::manual("codex"));
}
