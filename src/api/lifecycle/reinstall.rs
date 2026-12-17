use crate::api::contracts::RepositoryLifecycleRequest;
use crate::api::lifecycle::daemon::stop_managed_daemon;
use crate::api::lifecycle::files::{restore_file, snapshot_file};
use crate::api::lifecycle::hooks::{
    preserve_agent_hooks_config, reconcile_agent_hooks_for_lifecycle, snapshot_agent_hook_files,
};
use crate::api::lifecycle::instructions::upsert_instruction_block;
use crate::api::lifecycle::repository_mcp::{setup_mcp_config, snapshot_mcp_registration_files};
use crate::api::lifecycle::setup::setup_payload_for_root;
use crate::api::lifecycle::state::{
    canonical_or_self, reject_state_dir_root, remove_exact_path, remove_partial_state_tree,
    GraphStatePaths,
};
use crate::api::lifecycle::LifecycleOptions;
use crate::storage::atomic::write_bytes_atomically;
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};

mod activate;
mod complete;
mod preflight;
mod request;
mod seed;
pub(super) use request::reinstall_payload_for_request;
pub(super) struct ReinstallState {
    payload: serde_json::Value,
    pub(super) backup_path: Option<PathBuf>,
}

mod move_state;
pub(super) use move_state::reinstall_state;
mod choose;
mod delete;
mod names;
mod restore;
mod sibling;
mod validate;
use choose::next_backup_path;
use delete::remove_backup;
use restore::restore_backup;
use validate::validate_reinstall_backup_path;
pub(super) fn run_reinstall_activation_boundary<Activate, AfterActivate>(
    repo_root: &Path,
    paths: &GraphStatePaths,
    backup_path: Option<&Path>,
    activate: Activate,
    after_activate: AfterActivate,
) -> Result<serde_json::Value, String>
where
    Activate: FnOnce() -> Result<serde_json::Value, String>,
    AfterActivate: FnOnce(serde_json::Value) -> Result<serde_json::Value, String>,
{
    let activation_payload = match activate() {
        Ok(payload) => payload,
        Err(error) => {
            restore_backup(repo_root, &paths.state_dir, backup_path)?;
            return Err(error);
        }
    };
    remove_backup(repo_root, backup_path)?;
    after_activate(activation_payload)
}

#[cfg(test)]
#[test]
fn backup_suffix_must_be_numeric() {
    assert!(names::valid_backup_name(
        Some("a.codebaseGraph.reinstall-backup-5"),
        "a"
    ));
    assert!(!names::valid_backup_name(
        Some("a.codebaseGraph.reinstall-backup-a"),
        "a"
    ));
}

#[cfg(test)]
#[test]
fn preview_has_no_restorable_backup() {
    let state = move_state::preview(Path::new("state"), "dry_run", Some(Path::new("backup")));
    assert!(state.backup_path.is_none());
    assert_eq!(state.payload["backup_path"], "backup");
}

#[cfg(test)]
#[test]
fn empty_seed_does_not_create_state() {
    let paths = GraphStatePaths::derive(Path::new("missing"));
    assert!(seed::write(&paths, None).is_ok());
}
