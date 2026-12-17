use super::*;
pub(crate) fn run_agent_hook(client: AgentHookClient, config_path: &Path, input: &Value) -> Value {
    if client == AgentHookClient::GithubCopilot && env::var_os("COPILOT_AGENT_PROMPT").is_some() {
        return json!({});
    }
    let event = event_from_input(input);
    let config_path = config_path.to_path_buf();
    let config = read_install_config(&config_path);
    let root = config
        .as_ref()
        .ok()
        .and_then(|config| config_root(&config_path, config).ok());
    if let Some(root) = root.as_deref() {
        purge_cache(root);
    }

    dispatch(client, event, &config_path, input, root.as_deref())
}
fn dispatch(
    client: AgentHookClient,
    event: HookEvent,
    config_path: &Path,
    input: &Value,
    root: Option<&Path>,
) -> Value {
    match event {
        HookEvent::SessionStart | HookEvent::SubagentStart => {
            match run_graph_context(input, config_path) {
                Ok(context) => hook_output(client, event, context),
                Err(error) => hook_fallback(client, event, error),
            }
        }

        HookEvent::UserPromptSubmit => prompt::submit(client, config_path, input, root),
        HookEvent::PreToolUse | HookEvent::PostToolUse
            if client == AgentHookClient::GithubCopilot =>
        {
            delivery::cached(event, input, root)
        }
        _ => json!({}),
    }
}
