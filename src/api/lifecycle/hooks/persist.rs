use super::*;
pub(in crate::api::lifecycle) fn persist_agent_hooks_config(
    config_path: &Path,
    selection: &str,
    mcp_client: &str,
    union_existing: bool,
) -> Result<(), String> {
    if !config_path.exists() {
        return Ok(());
    }
    let mut payload = read_json_file(config_path)?;
    let mut clients = selection::installed(selection, mcp_client);
    if union_existing {
        merge(&payload, &mut clients);
    }
    payload["agent_hooks"] = json!({
        "format_version": 1,
        "policy": "advisory",
        "installed_clients": clients,
    });
    write_json_atomically(config_path, &payload).map_err(|error| {
        format!(
            "failed to persist agent-hook ownership in {}: {error}",
            config_path.display()
        )
    })
}
fn merge<'a>(payload: &'a serde_json::Value, clients: &mut Vec<&'a str>) {
    if let Some(existing) = payload
        .get("agent_hooks")
        .and_then(|value| value.get("installed_clients"))
        .and_then(serde_json::Value::as_array)
    {
        for client in existing.iter().filter_map(serde_json::Value::as_str) {
            if !clients.contains(&client) {
                clients.push(client);
            }
        }
        clients.sort_unstable();
    }
}
