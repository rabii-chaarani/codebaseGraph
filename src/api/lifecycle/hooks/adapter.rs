use super::*;
pub(super) fn apply(
    repo_root: &Path,
    config_path: &Path,
    clients: &[crate::agent_hooks::AgentHookClient],
    dry_run: bool,
    server_command: Option<&str>,
) -> Result<serde_json::Value, String> {
    if let Some(server_command) = server_command {
        crate::agent_hooks::reconcile_agent_hooks_with_command(
            repo_root,
            config_path,
            server_command,
            clients,
            dry_run,
        )
    } else {
        crate::agent_hooks::reconcile_agent_hooks(repo_root, config_path, clients, dry_run)
    }
}
pub(super) fn empty(
    config_path: &Path,
    selection: &str,
    mcp_client: &str,
    dry_run: bool,
    union_existing: bool,
) -> Result<serde_json::Value, String> {
    if !dry_run && !union_existing && config_path.exists() {
        persist_agent_hooks_config(config_path, selection, mcp_client, false)?;
    }
    Ok(preview::unsupported(selection, mcp_client))
}
pub(super) fn succeeded(payload: &serde_json::Value, dry_run: bool) -> bool {
    !dry_run && payload.get("action").and_then(serde_json::Value::as_str) != Some("failed")
}
