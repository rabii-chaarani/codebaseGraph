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

pub(super) fn reinstall_payload_for_request(
    request: &RepositoryLifecycleRequest,
    repo_root: &Path,
) -> Result<serde_json::Value, String> {
    let options = LifecycleOptions::from_request(request);
    let repo_root = repo_root.to_path_buf();
    reject_state_dir_root(&repo_root)?;

    let paths = GraphStatePaths::derive(&repo_root);
    let previous_setup_config = snapshot_file(&paths.config_path)?;
    let hook_snapshots = snapshot_agent_hook_files(&options, &repo_root)?;
    let mcp_snapshots = snapshot_mcp_registration_files(&options, &paths)?;
    if paths.config_path.exists() {
        setup_mcp_config(&options, &paths, true)?;
    }
    if !options.dry_run && paths.config_path.exists() {
        stop_managed_daemon(&paths.config_path, true, false)?;
    }
    let state = reinstall_state(&repo_root, &paths, options.dry_run)?;
    let install_result = if options.dry_run {
        setup_payload_for_root(&options, &repo_root)
    } else {
        run_reinstall_activation_boundary(
            &repo_root,
            &paths,
            state.backup_path.as_deref(),
            || {
                let mut activation_options = options.clone();
                activation_options.skip_mcp_config = true;
                activation_options.instructions_target = "skip".to_string();
                // `reinstall_state` moves the old .codebaseGraph directory
                // away before activation. Seed the replacement config with
                // its ownership metadata so setup can transactionally remove
                // deselected hook clients (and still preserve `none`).
                if let Some(previous) = previous_setup_config.as_deref() {
                    if let Some(parent) = paths.config_path.parent() {
                        fs::create_dir_all(parent).map_err(|error| {
                            format!(
                                "failed to recreate setup config directory {}: {error}",
                                parent.display()
                            )
                        })?;
                    }
                    write_bytes_atomically(&paths.config_path, previous).map_err(|error| {
                        format!(
                            "failed to seed replacement setup config {}: {error}",
                            paths.config_path.display()
                        )
                    })?;
                }
                setup_payload_for_root(&activation_options, &repo_root)
            },
            |mut payload| {
                let instructions = upsert_instruction_block(
                    &repo_root,
                    &options.instructions_target,
                    &paths.config_path,
                )?;
                let mcp_config = setup_mcp_config(&options, &paths, false)?;
                let agent_hooks = reconcile_agent_hooks_for_lifecycle(&options, &paths, false)?;
                if options.agent_hooks == "none" {
                    preserve_agent_hooks_config(
                        &paths.config_path,
                        previous_setup_config.as_deref(),
                    )?;
                }
                let payload_object = payload.as_object_mut().ok_or_else(|| {
                    "reinstall activation payload must be a JSON object".to_string()
                })?;
                payload_object.insert("instructions".to_string(), instructions);
                payload_object.insert("mcp_config".to_string(), mcp_config);
                payload_object.insert("agent_hooks".to_string(), agent_hooks);
                Ok(payload)
            },
        )
    };
    let install = match install_result {
        Ok(payload) => payload,
        Err(error) => {
            for (path, previous) in &hook_snapshots {
                let _ = restore_file(path, previous.as_deref());
            }
            for (path, previous) in &mcp_snapshots {
                let _ = restore_file(path, previous.as_deref());
            }
            return Err(error);
        }
    };

    Ok(json!({
        "ok": true,
        "repo_root": repo_root,
        "dry_run": options.dry_run,
        "state": state.payload,
        "install": install,
    }))
}

pub(super) struct ReinstallState {
    payload: serde_json::Value,
    pub(super) backup_path: Option<PathBuf>,
}

pub(super) fn reinstall_state(
    repo_root: &Path,
    paths: &GraphStatePaths,
    dry_run: bool,
) -> Result<ReinstallState, String> {
    if !paths.state_dir.exists() {
        return Ok(ReinstallState {
            payload: json!({
                "action": "unchanged",
                "path": paths.state_dir,
                "backup_path": serde_json::Value::Null,
            }),
            backup_path: None,
        });
    }
    let backup_path = next_backup_path(repo_root, &paths.state_dir)?;
    if dry_run {
        return Ok(ReinstallState {
            payload: json!({
                "action": "dry_run",
                "path": paths.state_dir,
                "backup_path": backup_path,
            }),
            backup_path: None,
        });
    }
    fs::rename(&paths.state_dir, &backup_path).map_err(|error| {
        format!(
            "failed to move existing graph state {} to {}: {error}",
            paths.state_dir.display(),
            backup_path.display()
        )
    })?;
    Ok(ReinstallState {
        payload: json!({
            "action": "backed_up",
            "path": paths.state_dir,
            "backup_path": backup_path,
        }),
        backup_path: Some(backup_path),
    })
}

fn next_backup_path(repo_root: &Path, state_dir: &Path) -> Result<PathBuf, String> {
    let parent = repo_root.parent().ok_or_else(|| {
        format!(
            "repository root {} must have a parent directory for reinstall backup",
            repo_root.display()
        )
    })?;
    let repo_name = repo_root
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("repository");
    for index in 0..1000 {
        let suffix = if index == 0 {
            "reinstall-backup".to_string()
        } else {
            format!("reinstall-backup-{index}")
        };
        let candidate = parent.join(format!("{repo_name}.codebaseGraph.{suffix}"));
        validate_reinstall_backup_path(repo_root, &candidate)?;
        if !candidate.exists() {
            return Ok(candidate);
        }
    }
    Err(format!(
        "failed to choose reinstall backup path outside repository {} for {}",
        repo_root.display(),
        state_dir.display()
    ))
}

fn validate_reinstall_backup_path(repo_root: &Path, candidate: &Path) -> Result<(), String> {
    let repo_root = canonical_or_self(repo_root);
    let repo_parent = repo_root.parent().ok_or_else(|| {
        format!(
            "repository root {} must have a parent directory for reinstall backup",
            repo_root.display()
        )
    })?;
    let candidate_parent = candidate.parent().ok_or_else(|| {
        format!(
            "reinstall backup path must have a parent directory: {}",
            candidate.display()
        )
    })?;
    if canonical_or_self(candidate_parent) != repo_parent {
        return Err(format!(
            "reinstall backup path must be a sibling of repository root {}: {}",
            repo_root.display(),
            candidate.display()
        ));
    }
    let repo_name = repo_root
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("repository");
    if !valid_backup_name(
        candidate.file_name().and_then(|value| value.to_str()),
        repo_name,
    ) {
        return Err(format!(
            "reinstall backup path must use the managed backup filename for repository {}: {}",
            repo_root.display(),
            candidate.display()
        ));
    }
    if let Ok(metadata) = fs::symlink_metadata(candidate) {
        if metadata.file_type().is_symlink() {
            return Err(format!(
                "refusing to use symlinked reinstall backup path {}",
                candidate.display()
            ));
        }
    }
    if candidate.starts_with(&repo_root) {
        return Err(format!(
            "reinstall backup path must live outside repository root {}: {}",
            repo_root.display(),
            candidate.display()
        ));
    }
    Ok(())
}

fn remove_backup(repo_root: &Path, path: Option<&Path>) -> Result<(), String> {
    let Some(path) = path else {
        return Ok(());
    };
    validate_reinstall_backup_path(repo_root, path)?;
    remove_exact_path(path).map_err(|error| {
        format!(
            "failed to remove reinstall backup {} after successful setup: {error}",
            path.display()
        )
    })
}

fn restore_backup(
    repo_root: &Path,
    state_dir: &Path,
    backup_path: Option<&Path>,
) -> Result<(), String> {
    let Some(backup_path) = backup_path else {
        if state_dir.exists() {
            remove_partial_state_tree(repo_root, state_dir).map_err(|error| {
                format!(
                    "failed to remove partial graph state {} after setup failure: {error}",
                    state_dir.display()
                )
            })?;
        }
        return Ok(());
    };
    if state_dir.exists() {
        remove_partial_state_tree(repo_root, state_dir).map_err(|error| {
            format!(
                "failed to remove partial graph state {} before restore: {error}",
                state_dir.display()
            )
        })?;
    }
    fs::rename(backup_path, state_dir).map_err(|error| {
        format!(
            "failed to restore graph state backup {} to {}: {error}",
            backup_path.display(),
            state_dir.display()
        )
    })
}

fn valid_backup_name(candidate_name: Option<&str>, repo_name: &str) -> bool {
    let Some(candidate_name) = candidate_name else {
        return false;
    };
    let prefix = format!("{repo_name}.codebaseGraph.reinstall-backup");
    if candidate_name == prefix {
        return true;
    }
    candidate_name
        .strip_prefix(&(prefix + "-"))
        .is_some_and(|suffix| !suffix.is_empty() && suffix.chars().all(|ch| ch.is_ascii_digit()))
}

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
