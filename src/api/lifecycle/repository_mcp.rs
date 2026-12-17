mod capture;
mod register;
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
mod daemon;
mod options;
mod setup;
mod skipped;
pub(super) use setup::setup_mcp_config;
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

#[cfg(test)]
#[test]
fn stdio_does_not_need_local_daemon() {
    assert!(!daemon::local(McpTransport::Stdio, "codex"));
    assert!(daemon::local(McpTransport::HttpDaemon, "all"));
}
