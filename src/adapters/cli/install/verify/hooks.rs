use super::*;
use crate::agent_hooks::{resolve_agent_hook_clients, verify_agent_hooks};
pub(super) fn verify_agent_hooks_for_install(
    descriptor: &serde_json::Value,
    client: &str,
    options: &McpInstallOptions,
) -> serde_json::Value {
    let selection = options.agent_hooks.as_str();
    let clients = match resolve_agent_hook_clients(selection, client) {
        Ok(clients) => clients,
        Err(error) => return json!({"ok": false, "error": error}),
    };
    if clients.is_empty() {
        return json!({
            "ok": true,
            "action": "not_applicable",
            "selection": selection,
            "clients": [],
        });
    }

    verify_selected(descriptor, selection, &clients)
}

fn verify_selected(
    descriptor: &serde_json::Value,
    selection: &str,
    clients: &[crate::agent_hooks::AgentHookClient],
) -> serde_json::Value {
    let Some(config) = descriptor["setup_config_path"].as_str() else {
        return missing(
            selection,
            "install response did not contain a setup config path",
        );
    };
    let Some(root) = descriptor["repo_root"].as_str() else {
        return missing(
            selection,
            "install response did not contain a repository root",
        );
    };
    match verify_agent_hooks(
        std::path::Path::new(root),
        std::path::Path::new(config),
        clients,
    ) {
        Ok(payload) => payload,
        Err(error) => json!({"ok": false, "selection": selection, "error": error}),
    }
}

fn missing(selection: &str, error: &str) -> serde_json::Value {
    json!({"ok":false,"action":"not_applicable","selection":selection,"error":error})
}
