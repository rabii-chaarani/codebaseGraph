use super::*;
pub(super) fn reload_instructions(client: AgentHookClient) -> &'static str {
    match client {
        AgentHookClient::Codex => {
            "Trust the project hook definition with /hooks, then start a new Codex session."
        }
        AgentHookClient::Claude => {
            "Trust the workspace if prompted, then restart Claude Code or begin a new session."
        }
        AgentHookClient::GithubCopilot => {
            "Reload the VS Code window or begin a new Copilot CLI session; organization policy may disable hooks."
        }
    }
}

pub fn hook_target_path(repo_root: &Path, client: AgentHookClient) -> PathBuf {
    match client {
        AgentHookClient::Codex => repo_root.join(".codex/hooks.json"),
        AgentHookClient::Claude => repo_root.join(".claude/settings.json"),
        AgentHookClient::GithubCopilot => repo_root.join(".github/hooks/codebase-graph.json"),
    }
}
