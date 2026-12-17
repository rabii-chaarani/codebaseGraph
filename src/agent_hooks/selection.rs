use super::AgentHookClient;
pub fn resolve_agent_hook_clients(
    selection: &str,
    mcp_client: &str,
) -> Result<Vec<AgentHookClient>, String> {
    let selection = selection.trim().to_ascii_lowercase();
    let selected = if selection.is_empty() || selection == "auto" {
        match mcp_client.trim().to_ascii_lowercase().as_str() {
            "codex" => vec![AgentHookClient::Codex],
            "claude" | "claude-project" => vec![AgentHookClient::Claude],
            "github-copilot" => vec![AgentHookClient::GithubCopilot],
            "all" => all_clients(),
            _ => Vec::new(),
        }
    } else if selection == "none" {
        Vec::new()
    } else if selection == "all" {
        all_clients()
    } else {
        vec![AgentHookClient::parse(&selection)?]
    };
    Ok(selected)
}

fn all_clients() -> Vec<AgentHookClient> {
    vec![
        AgentHookClient::Codex,
        AgentHookClient::Claude,
        AgentHookClient::GithubCopilot,
    ]
}
