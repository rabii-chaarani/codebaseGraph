use super::daemon::{
    attach_daemon_payload, ensure_http_config, ensure_managed_daemon, stop_managed_daemon,
};
use super::files::{restore_file, snapshot_file, FileSnapshots};
use super::hooks::{
    reconcile_agent_hooks_for_mcp_install, snapshot_agent_hook_files_for_selection,
};
use super::mcp::descriptor::build_mcp_descriptor;
use super::mcp::install::install_mcp_endpoint;
use super::mcp::metadata::manual_metadata_client;
use super::mcp::types::{
    McpClientInstallOptions, McpEndpointDescriptor, McpExistingEntryPolicy, McpInstallMode,
    McpServerDescriptor,
};
use super::repository_mcp::snapshot_mcp_registration_files_for_request;
use crate::api::context::RepoRuntime;
use crate::api::contracts::{ApiError, McpInstallRequest, McpTransport};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

pub(crate) fn install_mcp_client(
    request: &McpInstallRequest,
    runtime: &RepoRuntime,
) -> Result<Value, ApiError> {
    InstallPlan::prepare(request, runtime)
        .and_then(|plan| plan.run(request, runtime))
        .map_err(|error| ApiError::new("mcp_install_failed", error))
}

struct InstallPlan {
    transport: McpTransport,
    descriptor: McpServerDescriptor,
    endpoint: McpEndpointDescriptor,
    options: McpClientInstallOptions,
    preflight: Value,
    needs_local_daemon: bool,
}

mod daemon;
mod endpoint;
mod execute;
mod hooks;
mod http;
mod policy;
mod prepare;
mod result;
mod snapshot;
use result::install_payload;
fn descriptor_for(
    request: &McpInstallRequest,
    runtime: &RepoRuntime,
) -> Result<McpServerDescriptor, String> {
    build_mcp_descriptor(
        request.name.clone(),
        runtime.config_path.clone(),
        Some(runtime.repo_root.clone()),
    )
}

struct InstallRollback<'a> {
    config: Option<(&'a Path, Option<Vec<u8>>)>,
    hooks: FileSnapshots,
    registrations: FileSnapshots,
    native_registration: bool,
}

mod restore;
mod rollback;

#[cfg(test)]
#[test]
fn rollback_keeps_primary_first() {
    assert_eq!(
        rollback::describe("one".into(), vec!["two".into(), "three".into()], false),
        "one; two; three"
    );
}

#[cfg(test)]
#[test]
fn hooks_require_daemon_even_for_stdio() {
    assert!(policy::local(McpTransport::Stdio, "codex", true));
    assert!(!policy::local(McpTransport::Stdio, "codex", false));
}

#[cfg(test)]
#[test]
fn install_response_includes_hooks() {
    let value = result::install_payload(
        serde_json::json!({}),
        None,
        serde_json::json!({"action":"updated"}),
    );
    assert_eq!(value["agent_hooks"]["action"], "updated");
    assert!(value["daemon"].is_null());
}
