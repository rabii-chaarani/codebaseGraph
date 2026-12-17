use super::*;
pub(super) fn run(
    options: &LifecycleOptions,
    repo_root: &Path,
    paths: &GraphStatePaths,
    state: &ReinstallState,
    previous: Option<&[u8]>,
) -> Result<serde_json::Value, String> {
    if options.dry_run {
        return setup_payload_for_root(options, repo_root);
    }
    run_reinstall_activation_boundary(
        repo_root,
        paths,
        state.backup_path.as_deref(),
        || {
            let mut activation_options = options.clone();
            activation_options.skip_mcp_config = true;
            activation_options.instructions_target = "skip".to_string();
            seed::write(paths, previous)?;
            setup_payload_for_root(&activation_options, repo_root)
        },
        |payload| complete::register(options, repo_root, paths, previous, payload),
    )
}
