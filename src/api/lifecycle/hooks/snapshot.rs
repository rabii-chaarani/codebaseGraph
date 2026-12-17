use super::*;
pub(in crate::api::lifecycle) fn snapshot_agent_hook_files(
    options: &LifecycleOptions,
    repo_root: &Path,
) -> Result<BTreeMap<PathBuf, Option<Vec<u8>>>, String> {
    let mut clients =
        crate::agent_hooks::resolve_agent_hook_clients(&options.agent_hooks, &options.mcp_client)?;
    let config_path = repo_root.join(".codebaseGraph/config.json");
    for client in configured_agent_hook_clients(&config_path)? {
        if !clients.contains(&client) {
            clients.push(client);
        }
    }
    capture(repo_root, clients)
}
pub(in crate::api::lifecycle) fn snapshot_agent_hook_files_for_selection(
    selection: &str,
    mcp_client: &str,
    repo_root: &Path,
) -> Result<BTreeMap<PathBuf, Option<Vec<u8>>>, String> {
    let clients = crate::agent_hooks::resolve_agent_hook_clients(selection, mcp_client)?;
    capture(repo_root, clients)
}
fn capture(
    repo_root: &Path,
    clients: Vec<crate::agent_hooks::AgentHookClient>,
) -> Result<BTreeMap<PathBuf, Option<Vec<u8>>>, String> {
    let mut snapshots = BTreeMap::new();
    for client in clients {
        let path = crate::agent_hooks::hook_target_path(repo_root, client);
        snapshots.insert(path.clone(), snapshot_file(&path)?);
    }
    Ok(snapshots)
}
