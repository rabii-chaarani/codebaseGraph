use super::shell::*;
use super::*;
fn managed_hook(client: AgentHookClient, config_path: &Path, server_command: &str) -> Value {
    let command = hook_command(client, config_path, server_command);
    let command_windows = windows_hook_command(client, config_path, server_command);
    match client {
        AgentHookClient::Codex => json!({
            "type": "command",
            "command": command,
            "commandWindows": command_windows,
            "timeout": 3,
        }),
        AgentHookClient::Claude => json!({
            "type": "command",
            "command": server_command,
            "args": [
                "agent-hooks", "run", "--client", client.id(), "--config",
                config_path.to_string_lossy(), "--managed-id", MANAGED_ID
            ],
            "timeout": 3,
        }),
        AgentHookClient::GithubCopilot => copilot(server_command, &command, &command_windows),
    }
}
fn copilot(server_command: &str, command: &str, powershell_command: &str) -> Value {
    let executable = shell_quote(server_command);
    let powershell_executable = powershell_quote(server_command);
    let prompt_var = ["$", "{COPILOT_AGENT_PROMPT:-}"].concat();
    json!({
        "type": "command",
        "bash": format!(
            "if [ -n \"{prompt_var}\" ] || ! command -v {executable} >/dev/null 2>&1; then exit 0; fi; {command}"
        ),
        "powershell": format!(
            "if ($env:COPILOT_AGENT_PROMPT -or -not (Get-Command {powershell_executable} -ErrorAction SilentlyContinue)) {{ exit 0 }}; {powershell_command}"
        ),
        "timeout": 3,
    })
}
pub(super) fn handler(
    name: &str,
    client: AgentHookClient,
    config_path: &Path,
    server_command: &str,
) -> Value {
    let mut generated = if client == AgentHookClient::GithubCopilot {
        managed_hook(client, config_path, server_command)
    } else {
        json!({
            "hooks": [managed_hook(client, config_path, server_command)]
        })
    };
    if matches!(
        name,
        "PreToolUse" | "PostToolUse" | "preToolUse" | "postToolUse"
    ) {
        generated["matcher"] = Value::String(".*".to_string());
    }
    generated
}
