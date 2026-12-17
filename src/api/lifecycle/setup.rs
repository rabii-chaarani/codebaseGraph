use super::config::{
    json_file_would_change, selected_daemon_port, setup_config_payload, write_setup_config,
};
use super::daemon::stop_managed_daemon;
use super::files::{restore_file, snapshot_file, FileSnapshots};
use super::hooks::{
    preserve_agent_hooks_config, reconcile_agent_hooks_for_lifecycle, snapshot_agent_hook_files,
};
use super::instructions::{instruction_target_path, upsert_instruction_block};
use super::materialization::{
    dry_run_materialization_payload, existing_graph_materialization_payload,
    materialization_payload,
};
use super::mcp::metadata::manual_metadata_client;
use super::repository_mcp::{setup_mcp_config, snapshot_mcp_registration_files};
use super::state::{
    active_db_path, active_generation_id, active_manifest_path, managed_install_exists,
    reject_state_dir_root, remove_partial_state_tree, resolved_install_runtime, GraphStatePaths,
};
use super::LifecycleOptions;
use crate::api::contracts::{McpTransport, RepositoryLifecycleRequest};
use crate::api::materialization::{build_request, execute_materialization, MaterializeOptions};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

pub(super) fn setup_payload_for_request(
    request: &RepositoryLifecycleRequest,
    source_root: &Path,
) -> Result<Value, String> {
    setup_payload_for_root(&LifecycleOptions::from_request(request), source_root)
}

pub(super) fn setup_payload_for_root(
    options: &LifecycleOptions,
    source_root: &Path,
) -> Result<Value, String> {
    let plan = SetupPlan::prepare(options, source_root)?;
    let changes = if options.dry_run {
        plan.preview()?
    } else {
        plan.apply()?
    };
    Ok(plan.payload(changes))
}

struct SetupPlan<'a> {
    options: &'a LifecycleOptions,
    source_root: &'a Path,
    paths: GraphStatePaths,
    materialize_options: MaterializeOptions,
    daemon_port: u16,
    hooks_require_daemon: bool,
    config_payload: Value,
    instructions_path: Option<PathBuf>,
    graph_state_existed: bool,
    before: SetupSnapshots,
}

struct SetupSnapshots {
    state_dir_existed: bool,
    config: Option<Vec<u8>>,
    instructions: Option<(PathBuf, Option<Vec<u8>>)>,
    daemon_existed: bool,
    hooks: FileSnapshots,
    registrations: FileSnapshots,
}

struct SetupChanges {
    config_action: &'static str,
    instructions: Value,
    mcp_config: Value,
    agent_hooks: Value,
    materialization: Value,
}

mod apply;
mod daemon;
mod message;
mod paths;
mod payload;
mod prepare;
mod preview;
mod restore;
mod rollback;
mod snapshots;
mod storage;
mod summary;
mod write;

#[cfg(test)]
#[test]
fn primary_error_precedes_daemon_failure() {
    assert_eq!(
        rollback::describe("failed".into(), Some("busy".into())),
        "failed; daemon rollback failed: busy"
    );
}

#[cfg(test)]
#[test]
fn setup_plan_keeps_git_and_mode() {
    let options = LifecycleOptions {
        mode: "full".into(),
        include_fts: true,
        mcp_client: "none".into(),
        agent_hooks: "none".into(),
        mcp_config_path: None,
        skip_mcp_config: true,
        mcp_transport: McpTransport::default(),
        mcp_daemon_port: None,
        dry_run: true,
        instructions_target: "auto".into(),
    };
    let root = Path::new("repo");
    let settings = prepare::materialize(&options, root, &GraphStatePaths::derive(root));
    assert!(settings.use_git && settings.include_fts);
    assert_eq!(settings.mode, "full");
}

#[cfg(test)]
#[test]
fn absent_counts_are_zero() {
    let mut result = json!({});
    summary::attach(&mut result, json!({}));
    assert_eq!(result["database_written"], false);
    assert_eq!(result["node_rows"], 0);
    assert_eq!(result["diagnostics"], json!([]));
}
