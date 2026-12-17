use super::*;

pub(super) fn submit(
    client: AgentHookClient,
    config_path: &Path,
    input: &Value,
    root: Option<&Path>,
) -> Value {
    let event = HookEvent::UserPromptSubmit;
    let prompt = prompt_from_input(input);
    if prompt.is_empty() {
        return json!({});
    }
    match run_graph_context(input, config_path) {
        Ok(context) => {
            if client == AgentHookClient::GithubCopilot {
                if let Some(root) = root {
                    write_cache(root, &input_session_id(input, &prompt), &prompt, &context);
                }
            }
            hook_output(client, event, context)
        }
        Err(error) => hook_fallback(client, event, error),
    }
}
