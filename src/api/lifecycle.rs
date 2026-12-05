use crate::api::context::RepoRuntime;
use crate::api::contracts::{ApiError, McpTransport, RefreshRequest, RepositoryLifecycleRequest};
use crate::api::lifecycle::reinstall::reinstall_payload_for_request;
use crate::api::lifecycle::setup::setup_payload_for_request;
use crate::api::lifecycle::uninstall::uninstall_payload_for_request;
use crate::api::materialization::{execute_candidate_materialization, MaterializeOptions};
use std::path::PathBuf;

mod config;
mod daemon;
mod files;
mod hooks;
mod instructions;
mod materialization;
mod mcp;
mod mcp_install;
mod reinstall;
mod repository_mcp;
mod setup;
mod state;
mod uninstall;

#[cfg(test)]
mod tests;

pub use mcp::install::{install_mcp_endpoint, install_mcp_server};
pub use mcp::registry::{inspect_mcp_server, remove_mcp_server, rename_mcp_server};
pub(crate) use mcp::target::expand_path;
pub use mcp::target::{mcp_harness_capabilities, resolve_mcp_target, supported_mcp_clients};
pub use mcp::types::{
    McpClientInstallOptions, McpClientRemovalOptions, McpClientRenameOptions,
    McpEndpointDescriptor, McpExistingEntryPolicy, McpHarnessCapabilities, McpInstallMode,
    McpServerDescriptor, McpServerRegistration, McpTargetLocality, ResolvedMcpTarget,
};
pub(crate) use mcp_install::install_mcp_client;

pub(crate) fn is_retryable_refresh_failure(error: &str) -> bool {
    let normalized = error.to_ascii_lowercase();
    let source_changed = serde_json::from_str::<serde_json::Value>(error)
        .ok()
        .and_then(|value| {
            value
                .get("error")
                .and_then(serde_json::Value::as_str)
                .map(str::to_string)
        })
        .is_some_and(|kind| kind == "source_changed");
    crate::db_writer::is_transient_database_error(error)
        || source_changed
        || normalized.contains("materialization worker exited")
        || normalized.contains("worker process exited")
        || normalized.contains("worker disconnected")
}

pub(crate) fn setup_repository(
    request: &RepositoryLifecycleRequest,
    runtime: &RepoRuntime,
) -> Result<serde_json::Value, ApiError> {
    validate_lifecycle_action(request, "setup")?;
    setup_payload_for_request(request, &runtime.repo_root)
        .map_err(|error| ApiError::new("setup_failed", error))
}

pub(crate) fn reinstall_repository(
    request: &RepositoryLifecycleRequest,
    runtime: &RepoRuntime,
) -> Result<serde_json::Value, ApiError> {
    validate_lifecycle_action(request, "reinstall")?;
    reinstall_payload_for_request(request, &runtime.repo_root)
        .map_err(|error| ApiError::new("reinstall_failed", error))
}

pub(crate) fn uninstall_repository(
    request: &RepositoryLifecycleRequest,
    runtime: &RepoRuntime,
) -> Result<serde_json::Value, ApiError> {
    validate_lifecycle_action(request, "uninstall")?;
    uninstall_payload_for_request(request, &runtime.repo_root)
        .map_err(|error| ApiError::new("uninstall_failed", error))
}

fn validate_lifecycle_action(
    request: &RepositoryLifecycleRequest,
    expected: &str,
) -> Result<(), ApiError> {
    if request.action == expected {
        Ok(())
    } else {
        Err(ApiError::new(
            "invalid_lifecycle_action",
            format!(
                "lifecycle request action {} does not match {expected}",
                request.action
            ),
        ))
    }
}

pub(crate) fn refresh_repository(
    request: &RefreshRequest,
    runtime: &RepoRuntime,
) -> Result<serde_json::Value, ApiError> {
    let options = MaterializeOptions {
        source_root: Some(runtime.repo_root.clone()),
        config: runtime.config_path.clone(),
        db: Some(runtime.db_path.clone()),
        manifest: Some(runtime.manifest_path.clone()),
        storage_root: runtime.storage_root.clone(),
        use_git: false,
        mode: request.mode.clone(),
        include_fts: request.include_fts,
        git_diff: false,
        git_base: None,
        include_patterns: Vec::new(),
        exclude_patterns: Vec::new(),
        candidate_paths: request.paths.clone(),
        parallel: request.parallel,
        progress: request.progress,
        plan_only: false,
        ..MaterializeOptions::default()
    };

    let (_request, response) =
        execute_candidate_materialization(&options, options.candidate_paths.clone()).map_err(
            |error| {
                let retryable = is_retryable_refresh_failure(&error);
                ApiError::new("refresh_failed", error).retryable(retryable)
            },
        )?;
    Ok(serde_json::to_value(response).unwrap_or_else(|_| serde_json::json!({})))
}

#[derive(Debug, Clone)]
struct LifecycleOptions {
    mode: String,
    include_fts: bool,
    mcp_client: String,
    agent_hooks: String,
    mcp_config_path: Option<PathBuf>,
    skip_mcp_config: bool,
    mcp_transport: McpTransport,
    mcp_daemon_port: Option<u16>,
    dry_run: bool,
    instructions_target: String,
}

impl LifecycleOptions {
    fn from_request(request: &RepositoryLifecycleRequest) -> Self {
        Self {
            mode: request.mode.clone(),
            include_fts: request.include_fts,
            mcp_client: request
                .mcp_client
                .clone()
                .unwrap_or_else(|| "codex".to_string()),
            agent_hooks: request.agent_hooks.clone(),
            mcp_config_path: request.mcp_config_path.clone(),
            skip_mcp_config: request.skip_mcp_config,
            mcp_transport: request.mcp_transport,
            mcp_daemon_port: request.mcp_daemon_port,
            dry_run: request.dry_run,
            instructions_target: request
                .instructions_target
                .clone()
                .unwrap_or_else(|| "auto".to_string()),
        }
    }
}
