use super::*;
pub(super) fn update_ownership(
    setup_config: &Path,
    clients: &[AgentHookClient],
    install: bool,
) -> Result<(), String> {
    let mut payload = load_json(setup_config)?;
    let object = payload
        .as_object_mut()
        .ok_or_else(|| "setup config must be a JSON object".to_string())?;
    let agent_hooks = object
        .entry("agent_hooks".to_string())
        .or_insert_with(|| json!({}));
    if !agent_hooks.is_object() {
        return Err("setup config agent_hooks must be an object".to_string());
    }
    agent_hooks["format_version"] = json!(1);
    agent_hooks["policy"] = json!("advisory");

    agent_hooks["installed_clients"] = json!(updated_clients(agent_hooks, clients, install));
    write_json(setup_config, &payload)
}

pub(super) fn updated_clients(
    agent_hooks: &Value,
    clients: &[AgentHookClient],
    install: bool,
) -> Vec<String> {
    let mut installed = agent_hooks
        .get("installed_clients")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect::<Vec<_>>();

    for client in clients {
        if install {
            installed.push(client.id().to_string());
        } else {
            installed.retain(|value| value != client.id());
        }
    }
    installed.sort();
    installed.dedup();
    installed
}
