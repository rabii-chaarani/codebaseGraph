use super::*;
pub(super) fn shell_quote(value: &str) -> String {
    if cfg!(windows) {
        format!("\"{}\"", value.replace('"', "\\\""))
    } else {
        format!("'{}'", value.replace('\'', "'\\''"))
    }
}

pub(super) fn powershell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

pub(super) fn hook_command(
    client: AgentHookClient,
    config_path: &Path,
    server_command: &str,
) -> String {
    format!(
        "{} agent-hooks run --client {} --config {} --managed-id {}",
        shell_quote(server_command),
        client.id(),
        shell_quote(&config_path.to_string_lossy()),
        MANAGED_ID
    )
}

pub(super) fn windows_hook_command(
    client: AgentHookClient,
    config_path: &Path,
    server_command: &str,
) -> String {
    format!(
        "& {} agent-hooks run --client {} --config {} --managed-id {}",
        powershell_quote(server_command),
        client.id(),
        powershell_quote(&config_path.to_string_lossy()),
        MANAGED_ID
    )
}
