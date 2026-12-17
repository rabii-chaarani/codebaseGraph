use super::*;
pub(super) fn merge_hooks(
    client: AgentHookClient,
    mut root: Value,
    config_path: &Path,
    server_command: &str,
) -> Result<(Value, bool), String> {
    let hooks = hooks_object(&mut root, client)?;
    let mut changed = false;
    for name in event_names(client) {
        let entries = hooks
            .entry(*name)
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .ok_or_else(|| format!("agent hook event {name} must be an array"))?;
        cleanup::remove_entries(entries);
        entries.push(commands::handler(name, client, config_path, server_command));
        changed = true;
    }
    Ok((root, changed))
}
fn hooks_object(
    root: &mut Value,
    client: AgentHookClient,
) -> Result<&mut Map<String, Value>, String> {
    let root_obj = root
        .as_object_mut()
        .ok_or_else(|| "agent hook configuration must be a JSON object".to_string())?;
    if client == AgentHookClient::GithubCopilot && !root_obj.contains_key("version") {
        root_obj.insert("version".to_string(), json!(1));
    }
    if !root_obj.get("hooks").is_some_and(Value::is_object) {
        root_obj.insert("hooks".to_string(), Value::Object(Map::new()));
    }
    let hooks = root_obj
        .get_mut("hooks")
        .and_then(Value::as_object_mut)
        .ok_or_else(|| "agent hook configuration hooks must be an object".to_string())?;
    Ok(hooks)
}
