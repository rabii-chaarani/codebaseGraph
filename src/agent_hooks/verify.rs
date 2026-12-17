use super::*;
pub(crate) fn verify_agent_hooks(
    repo_root: &Path,
    setup_config: &Path,
    clients: &[AgentHookClient],
) -> Result<Value, String> {
    let (root, setup_config) = roots::validated(repo_root, setup_config, false)?;
    let results = clients
        .iter()
        .map(|&client| client_report(client, &root, &setup_config))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(json!({"ok": results.iter().all(|item| item["ok"] == true), "clients": results}))
}

fn client_report(
    client: AgentHookClient,
    root: &Path,
    setup_config: &Path,
) -> Result<Value, String> {
    let path = hook_target_path(root, client);
    let value = load_json(&path)?;
    let hooks = value.get("hooks").and_then(Value::as_object);

    let event_details = events(client, hooks);
    let all_events_present = event_details
        .iter()
        .all(|event| event["ok"].as_bool().unwrap_or(false));
    let managed_handler_count = event_details
        .iter()
        .filter_map(|event| event["managed_handler_count"].as_u64())
        .sum::<u64>();
    let runner_ok = fails_open(client, setup_config);
    Ok(json!({
        "client": client.id(),
        "path": path,
        "ok": all_events_present && runner_ok,
        "managed_handler_count": managed_handler_count,
        "events": event_details,
        "runner_smoke": if runner_ok { "fail_open" } else { "failed" },
        "trust_required": true,
        "restart_instructions": reload_instructions(client),
    }))
}
pub(super) fn events(client: AgentHookClient, hooks: Option<&Map<String, Value>>) -> Vec<Value> {
    event_names(client)
        .iter()
        .map(|name| {
            let managed_handler_count = hooks
                .and_then(|events| events.get(*name))
                .map(count_managed_handlers)
                .unwrap_or(0);
            json!({
                "event": name,
                "managed_handler_count": managed_handler_count,
                "ok": managed_handler_count > 0,
            })
        })
        .collect()
}
fn count_managed_handlers(event: &Value) -> u64 {
    event
        .as_array()
        .into_iter()
        .flatten()
        .map(|entry| {
            let direct = managed_command(entry) as u64;
            let nested = entry
                .get("hooks")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter(|child| managed_command(child))
                .count() as u64;
            direct + nested
        })
        .sum()
}

fn fails_open(client: AgentHookClient, setup_config: &Path) -> bool {
    run_agent_hook_json(client, setup_config, "{")["advisory"] == true
}
