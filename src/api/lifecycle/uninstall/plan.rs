use super::*;
pub(in crate::api::lifecycle) fn uninstall_payload_for_request(
    request: &RepositoryLifecycleRequest,
    repo_root: &Path,
) -> Result<serde_json::Value, String> {
    let paths = GraphStatePaths::derive(repo_root);
    let config_path = config(request, &paths);
    // Hooks are repository-scoped even when the MCP selection targets one client.
    let agent_hooks =
        remove_all_agent_hooks_for_uninstall(repo_root, config_path, request.dry_run)?;
    let server_name = uninstall_server_name(repo_root, config_path)?;
    let remove = |dry_run| clients::remove(request, repo_root, config_path, &server_name, dry_run);
    remove(true)?;
    let daemon = stop_if_present(config_path, request.dry_run)?;
    let state = uninstall_state_dir(repo_root, &paths.state_dir, request.dry_run)?;
    let instructions = uninstall_instruction_blocks(repo_root, request.dry_run)?;
    let mcp_clients = remove(request.dry_run)?;
    Ok(json!({
        "ok": true,
        "repo_root": repo_root,
        "config_path": config_path,
        "server_name": server_name,
        "dry_run": request.dry_run,
        "state": state,
        "instructions": instructions,
        "mcp_clients": mcp_clients,
        "agent_hooks": agent_hooks,
        "daemon": daemon,
    }))
}

fn config<'a>(request: &'a RepositoryLifecycleRequest, paths: &'a GraphStatePaths) -> &'a Path {
    request
        .repo
        .config_path
        .as_deref()
        .unwrap_or(&paths.config_path)
}
