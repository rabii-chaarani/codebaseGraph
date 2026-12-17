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

impl<'a> SetupPlan<'a> {
    fn prepare(options: &'a LifecycleOptions, source_root: &'a Path) -> Result<Self, String> {
        let paths = GraphStatePaths::derive(source_root);
        reject_state_dir_root(source_root)?;
        let hooks_require_daemon = !crate::agent_hooks::resolve_agent_hook_clients(
            &options.agent_hooks,
            &options.mcp_client,
        )?
        .is_empty();
        let materialize_options = MaterializeOptions {
            source_root: Some(source_root.to_path_buf()),
            config: Some(paths.config_path.clone()),
            mode: options.mode.clone(),
            include_fts: options.include_fts,
            use_git: true,
            ..MaterializeOptions::default()
        };
        let daemon_port = selected_daemon_port(&paths, source_root, options.mcp_daemon_port)?;
        let config_payload = setup_config_payload(&paths, source_root, daemon_port);
        let instructions_path = instruction_target_path(source_root, &options.instructions_target)?;
        let state_dir_existed = paths.state_dir.exists();
        let graph_state_existed = managed_install_exists(&paths);
        let config = snapshot_file(&paths.config_path)?;
        let instructions = instructions_path
            .as_ref()
            .map(|path| snapshot_file(path).map(|previous| (path.clone(), previous)))
            .transpose()?;
        let daemon_existed = paths.state_dir.join("mcp-daemon.json").exists();
        let hooks = snapshot_agent_hook_files(options, source_root)?;
        let registrations = snapshot_mcp_registration_files(options, &paths)?;

        Ok(Self {
            options,
            source_root,
            paths,
            materialize_options,
            daemon_port,
            hooks_require_daemon,
            config_payload,
            instructions_path,
            graph_state_existed,
            before: SetupSnapshots {
                state_dir_existed,
                config,
                instructions,
                daemon_existed,
                hooks,
                registrations,
            },
        })
    }

    fn payload(&self, changes: SetupChanges) -> Value {
        let paths = &self.paths;
        let runtime = resolved_install_runtime(self.source_root);
        let materialization = changes.materialization;
        json!({
            "ok": true,
            "repo_root": self.source_root,
            "repo_name": paths.repo_name,
            "state_dir": paths.state_dir,
            "db_path": runtime
                .as_ref()
                .map(|runtime| runtime.db_path.clone())
                .unwrap_or_else(|_| active_db_path(paths)),
            "database_path": runtime
                .as_ref()
                .map(|runtime| runtime.db_path.clone())
                .unwrap_or_else(|_| active_db_path(paths)),
            "manifest_path": runtime
                .as_ref()
                .map(|runtime| runtime.manifest_path.clone())
                .unwrap_or_else(|_| active_manifest_path(paths)),
            "config_path": paths.config_path,
            "storage_root": runtime
                .as_ref()
                .ok()
                .and_then(|runtime| runtime.storage_root.clone())
                .unwrap_or_else(|| paths.state_dir.join("storage")),
            "storage_format": runtime
                .as_ref()
                .map(|runtime| runtime.storage_format())
                .unwrap_or("managed_v2"),
            "writable": runtime
                .as_ref()
                .map(|runtime| runtime.writable)
                .unwrap_or(true),
            "active_generation": runtime
                .as_ref()
                .ok()
                .and_then(|runtime| runtime.active_generation.clone())
                .or_else(|| active_generation_id(paths)),
            "pending_runs": runtime
                .as_ref()
                .map(|runtime| runtime.pending_runs)
                .unwrap_or(0),
            "cleanup_pending": runtime
                .as_ref()
                .map(|runtime| runtime.cleanup_pending)
                .unwrap_or(false),
            "config_action": changes.config_action,
            "mcp_config": changes.mcp_config,
            "agent_hooks": changes.agent_hooks,
            "instructions": changes.instructions,
            "materialization": materialization,
            "database_written": materialization.get("database_written").cloned().unwrap_or(json!(false)),
            "skipped": materialization.get("skipped").cloned().unwrap_or(json!(0)),
            "node_rows": materialization.get("node_rows").cloned().unwrap_or(json!(0)),
            "edge_rows": materialization.get("edge_rows").cloned().unwrap_or(json!(0)),
            "connector_rows": materialization.get("connector_rows").cloned().unwrap_or(json!(0)),
            "diagnostics": materialization.get("diagnostics").cloned().unwrap_or(json!([])),
        })
    }
}
mod apply;
mod daemon;
mod message;
mod preview;
mod restore;
mod rollback;
mod write;

#[cfg(test)]
#[test]
fn primary_error_precedes_daemon_failure() {
    assert_eq!(
        rollback::describe("failed".into(), Some("busy".into())),
        "failed; daemon rollback failed: busy"
    );
}
