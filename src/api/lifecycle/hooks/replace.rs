use super::*;
pub(in crate::api::lifecycle) fn reconcile_agent_hooks_for_lifecycle(
    options: &LifecycleOptions,
    paths: &GraphStatePaths,
    dry_run: bool,
) -> Result<serde_json::Value, String> {
    let repo_root = paths.state_dir.parent().unwrap_or_else(|| Path::new("."));
    let descriptor = build_mcp_descriptor(
        Some("codebase_graph".to_string()),
        Some(paths.config_path.clone()),
        Some(repo_root.to_path_buf()),
    )?;
    let removal = stale::remove_stale(options, paths, repo_root, dry_run)?;
    let mut payload = reconcile_agent_hooks_for_mcp_install(
        &options.agent_hooks,
        &options.mcp_client,
        repo_root,
        Some(&paths.config_path),
        dry_run,
        false,
        Some(&descriptor.command),
    )?;
    if let Some(removal) = removal {
        if let Some(object) = payload.as_object_mut() {
            object.insert("removed".to_string(), removal);
        }
    }
    Ok(payload)
}
