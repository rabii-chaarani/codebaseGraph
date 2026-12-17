use crate::api::contracts::RepositoryLifecycleRequest;
use crate::api::lifecycle::daemon::stop_managed_daemon;
use crate::api::lifecycle::hooks::remove_all_agent_hooks_for_uninstall;
use crate::api::lifecycle::instructions::uninstall_instruction_blocks;
use crate::api::lifecycle::repository_mcp::{uninstall_mcp_clients, uninstall_server_name};
use crate::api::lifecycle::state::{remove_partial_state_tree, GraphStatePaths};
use serde_json::json;
use std::path::Path;

mod plan;
pub(super) use plan::uninstall_payload_for_request;
mod clients;
fn stop_if_present(config_path: &Path, dry_run: bool) -> Result<Option<serde_json::Value>, String> {
    config_path
        .exists()
        .then(|| stop_managed_daemon(config_path, true, dry_run))
        .transpose()
}
fn uninstall_state_dir(
    repo_root: &Path,
    path: &Path,
    dry_run: bool,
) -> Result<serde_json::Value, String> {
    if !path.exists() {
        return Ok(json!({"action": "unchanged", "path": path}));
    }
    if !dry_run {
        remove_partial_state_tree(repo_root, path).map_err(|error| {
            format!(
                "failed to remove state directory {}: {error}",
                path.display()
            )
        })?;
    }
    Ok(json!({"action": if dry_run { "dry_run" } else { "removed" }, "path": path}))
}

#[cfg(test)]
#[test]
fn default_client_removes_all() {
    assert_eq!(clients::selected(None), "all");
    assert_eq!(clients::selected(Some("codex")), "codex");
}
