use super::*;
pub(super) fn remove_stale(
    options: &LifecycleOptions,
    paths: &GraphStatePaths,
    repo_root: &Path,
    dry_run: bool,
) -> Result<Option<serde_json::Value>, String> {
    if options.agent_hooks == "none" {
        // Explicit none preserves managed clients.
        return Ok(None);
    }
    // The caller snapshots both sets before removal.
    let desired =
        crate::agent_hooks::resolve_agent_hook_clients(&options.agent_hooks, &options.mcp_client)?;
    let previous = configured_agent_hook_clients(&paths.config_path)?;
    let stale = previous
        .iter()
        .copied()
        .filter(|client| !desired.contains(client))
        .collect::<Vec<_>>();
    if stale.is_empty() {
        return Ok(None);
    }
    crate::agent_hooks::remove_agent_hooks(repo_root, &paths.config_path, &stale, dry_run).map(Some)
}
