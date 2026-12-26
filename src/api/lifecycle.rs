use crate::api::context::RepoRuntime;
use crate::api::contracts::{ApiError, RefreshRequest, RepositoryLifecycleRequest};
use crate::api::lifecycle::reinstall::reinstall_payload_for_request;
use crate::api::lifecycle::setup::setup_payload_for_request;
use crate::api::lifecycle::uninstall::uninstall_payload_for_request;
use crate::api::materialization::{execute_candidate_materialization, MaterializeOptions};
use std::path::PathBuf;

mod config;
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

pub use mcp::install::install_mcp_server;
pub use mcp::registry::{inspect_mcp_server, remove_mcp_server, rename_mcp_server};
pub(crate) use mcp::target::expand_path;
pub use mcp::target::{mcp_harness_capabilities, resolve_mcp_target, supported_mcp_clients};
pub use mcp::types::{
    McpClientInstallOptions, McpClientRemovalOptions, McpClientRenameOptions,
    McpExistingEntryPolicy, McpHarnessCapabilities, McpInstallMode, McpServerDescriptor,
    McpServerRegistration, McpTargetLocality, ResolvedMcpTarget,
};
pub(crate) use mcp_install::install_mcp_client;

mod action;
pub(crate) use action::{reinstall_repository, setup_repository, uninstall_repository};
mod retry;
pub(crate) use retry::is_retryable_refresh_failure;
mod refresh;
pub(crate) use refresh::refresh_repository;
#[derive(Debug, Clone)]
struct LifecycleOptions {
    mode: String,
    include_fts: bool,
    mcp_client: String,
    agent_hooks: String,
    mcp_config_path: Option<PathBuf>,
    skip_mcp_config: bool,
    dry_run: bool,
    instructions_target: String,
}

mod options;

#[cfg(test)]
#[test]
fn retry_requires_structured_source_change() {
    assert!(retry::is_retryable_refresh_failure(
        r#"{"error":"source_changed"}"#
    ));
    assert!(!retry::is_retryable_refresh_failure("not source_changed"));
}
pub(crate) use mcp::migration::Migration;

fn without_block(existing: &str, start: usize, after_end: usize) -> String {
    let before = existing[..start].trim_end();
    let after = existing[after_end..].trim_start();
    match (before.is_empty(), after.is_empty()) {
        (true, true) => String::new(),
        (true, false) => format!("{after}\n"),
        (false, true) => format!("{before}\n"),
        (false, false) => format!("{before}\n\n{after}"),
    }
}
#[test]
fn block_removal_preserves_surrounding_text() {
    for (input, expected) in [
        ("x", ""),
        ("x  after", "after\n"),
        ("before  x", "before\n"),
        ("before x after", "before\n\nafter"),
    ] {
        let start = input.find('x').unwrap();
        assert_eq!(without_block(input, start, start + 1), expected);
    }
}
