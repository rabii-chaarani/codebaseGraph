use super::*;
pub(in crate::api::lifecycle) fn reinstall_payload_for_request(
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
    preflight::check(&options, &paths)?;
    let state = reinstall_state(&repo_root, &paths, options.dry_run)?;
    let result = activate::run(
        &options,
        &repo_root,
        &paths,
        &state,
        previous_setup_config.as_deref(),
    );
    let install = result.inspect_err(|_| {
        for (path, previous) in hook_snapshots.iter().chain(&mcp_snapshots) {
            let _ = restore_file(path, previous.as_deref());
        }
    })?;
    Ok(report(&repo_root, &options, state, install))
}
fn report(
    repo_root: &Path,
    options: &LifecycleOptions,
    state: ReinstallState,
    install: serde_json::Value,
) -> serde_json::Value {
    json!({
        "ok": true,
        "repo_root": repo_root,
        "dry_run": options.dry_run,
        "state": state.payload,
        "install": install,
    })
}
