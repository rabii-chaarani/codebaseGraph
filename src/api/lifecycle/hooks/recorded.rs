use super::*;
pub(super) fn configured_agent_hook_clients(
    config_path: &Path,
) -> Result<Vec<crate::agent_hooks::AgentHookClient>, String> {
    if !config_path.exists() {
        return Ok(Vec::new());
    }
    let payload = read_json_file(config_path)?;
    let Some(installed) = payload
        .get("agent_hooks")
        .and_then(|value| value.get("installed_clients"))
        .and_then(serde_json::Value::as_array)
    else {
        return Ok(Vec::new());
    };
    let mut clients = Vec::new();
    for value in installed.iter().filter_map(serde_json::Value::as_str) {
        if let Ok(mut resolved) = crate::agent_hooks::resolve_agent_hook_clients(value, "none") {
            if let Some(client) = resolved.pop() {
                if !clients.contains(&client) {
                    clients.push(client);
                }
            }
        }
    }
    Ok(clients)
}
