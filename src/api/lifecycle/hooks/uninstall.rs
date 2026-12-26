use super::*;
pub(in crate::api::lifecycle) fn remove_all_agent_hooks_for_uninstall(
    repo_root: &Path,
    config_path: &Path,
    dry_run: bool,
) -> Result<serde_json::Value, String> {
    if !config_path.exists() {
        return Ok(unavailable("all"));
    }
    let payload = read_json_file(config_path)?;
    let clients = if payload
        .get("agent_hooks")
        .and_then(|value| value.get("installed_clients"))
        .and_then(serde_json::Value::as_array)
        .is_some()
    {
        configured_agent_hook_clients(config_path)?
    } else {
        crate::agent_hooks::resolve_agent_hook_clients("all", "all")?
    };
    if clients.is_empty() {
        return Ok(json!({
            "action": "unchanged",
            "selection": "recorded",
            "clients": [],
            "reason": "no managed agent-hook clients recorded",
        }));
    }
    crate::agent_hooks::remove_agent_hooks(repo_root, config_path, &clients, dry_run)
}
pub(super) fn unavailable(selection: &str) -> serde_json::Value {
    json!({
        "action": "not_applicable",
        "selection": selection,
        "clients": [],
        "reason": "repository setup config is unavailable",
    })
}
