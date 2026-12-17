use super::*;
pub(super) fn run(options: &AgentHooksOptions, stdout: &mut impl Write) -> Result<(), String> {
    if options.managed_id != MANAGED_ID {
        return Ok(());
    }
    let client = AgentHookClient::parse_for_cli(&options.client)?;
    let (_, config) = options.paths()?;
    let mut stdin = io::stdin().lock();
    run_agent_hook_stdin(client, &config, &mut stdin, stdout)
}
trait CliClient {
    fn parse_for_cli(value: &str) -> Result<Self, String>
    where
        Self: Sized;
}

impl CliClient for AgentHookClient {
    fn parse_for_cli(value: &str) -> Result<Self, String> {
        match value {
            "codex" => Ok(Self::Codex),
            "claude" | "claude-project" => Ok(Self::Claude),
            "github-copilot" | "copilot" => Ok(Self::GithubCopilot),
            other => Err(format!("unsupported agent hook client: {other}")),
        }
    }
}
