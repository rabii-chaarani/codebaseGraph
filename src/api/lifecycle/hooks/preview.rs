use super::*;
pub(super) fn disabled() -> serde_json::Value {
    json!({
        "action": "skipped",
        "selection": "none",
        "clients": [],
        "reason": "disabled",
    })
}
pub(super) fn unsupported(selection: &str, mcp_client: &str) -> serde_json::Value {
    json!({
        "action": "not_applicable",
        "selection": selection,
        "clients": [],
        "reason": format!("MCP client {mcp_client} has no local agent-hook adapter"),
    })
}
pub(super) fn targets(
    selection: &str,
    repo_root: &Path,
    clients: &[crate::agent_hooks::AgentHookClient],
) -> serde_json::Value {
    json!({
        "action": "dry_run",
        "selection": selection,
        "managed_id": crate::agent_hooks::MANAGED_ID,
        "clients": clients
            .iter()
            .map(|client| json!({
                "client": client.id(),
                "action": "dry_run",
                "path": crate::agent_hooks::hook_target_path(repo_root, *client),
                "trust_required": true,
            }))
            .collect::<Vec<_>>(),
    })
}
