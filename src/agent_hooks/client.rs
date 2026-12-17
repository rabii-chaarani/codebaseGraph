#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentHookClient {
    Codex,
    Claude,
    GithubCopilot,
}

impl AgentHookClient {
    pub fn id(self) -> &'static str {
        match self {
            Self::Codex => "codex",
            Self::Claude => "claude",
            Self::GithubCopilot => "github-copilot",
        }
    }
}
