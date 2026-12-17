use super::*;
impl AgentHookClient {
    pub(super) fn parse(value: &str) -> Result<Self, String> {
        match value.trim().to_ascii_lowercase().as_str() {
            "codex" => Ok(Self::Codex),
            "claude" | "claude-project" => Ok(Self::Claude),
            "github-copilot" | "copilot" => Ok(Self::GithubCopilot),
            other => Err(format!(
                "unsupported agent hook client: {other}; expected codex, claude, github-copilot, or all"
            )),
        }
    }
}

pub(super) fn event_names(client: AgentHookClient) -> &'static [&'static str] {
    match client {
        AgentHookClient::Codex | AgentHookClient::Claude => &[
            "SessionStart",
            "UserPromptSubmit",
            "PreToolUse",
            "SubagentStart",
        ],
        AgentHookClient::GithubCopilot => &[
            "sessionStart",
            "userPromptSubmitted",
            "preToolUse",
            "postToolUse",
            "subagentStart",
        ],
    }
}
