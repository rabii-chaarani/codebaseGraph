use super::files::{restore_file, snapshot_file, FileSnapshots};
use super::hooks::{
    reconcile_agent_hooks_for_mcp_install, snapshot_agent_hook_files_for_selection,
};
use super::mcp::descriptor::build_mcp_descriptor;
use super::mcp::install::install_mcp_endpoint;
use super::mcp::types::{
    McpClientInstallOptions, McpEndpointDescriptor, McpExistingEntryPolicy, McpInstallMode,
    McpServerDescriptor,
};
use super::repository_mcp::snapshot_mcp_registration_files_for_request;
use crate::api::context::RepoRuntime;
use crate::api::contracts::{ApiError, McpInstallRequest, McpTransport};
use serde_json::Value;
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
    descriptor: McpServerDescriptor,
    endpoint: McpEndpointDescriptor,
    options: McpClientInstallOptions,
    preflight: Value,
}

mod execute;
mod hooks;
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
fn install_response_includes_hooks() {
    let value = result::install_payload(
        serde_json::json!({}),
        serde_json::json!({"action":"updated"}),
    );
    assert_eq!(value["agent_hooks"]["action"], "updated");
    assert!(value["daemon"].is_null());
}
