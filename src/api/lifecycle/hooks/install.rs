use super::*;
/// Resolve and reconcile the repository-local hook adapters after MCP
/// preflight/registration has succeeded. The hook service owns its own file
/// merge transaction; this layer only maps lifecycle policy to the selected
/// clients and records the result in the operation payload.
pub(in crate::api::lifecycle) fn reconcile_agent_hooks_for_mcp_install(
    selection: &str,
    mcp_client: &str,
    repo_root: &Path,
    setup_config_path: Option<&Path>,
    dry_run: bool,
    union_existing: bool,
    server_command: Option<&str>,
) -> Result<serde_json::Value, String> {
    if selection == "none" {
        return Ok(preview::disabled());
    }
    let Some(config_path) = setup_config_path else {
        return Ok(uninstall::unavailable(selection));
    };
    let clients = crate::agent_hooks::resolve_agent_hook_clients(selection, mcp_client)?;
    if clients.is_empty() {
        return adapter::empty(config_path, selection, mcp_client, dry_run, union_existing);
    }
    if !config_path.exists() && dry_run {
        return Ok(preview::targets(selection, repo_root, &clients));
    }
    let payload = adapter::apply(repo_root, config_path, &clients, dry_run, server_command)?;
    if adapter::succeeded(&payload, dry_run) {
        persist_agent_hooks_config(config_path, selection, mcp_client, union_existing)?;
    }
    Ok(payload)
}
