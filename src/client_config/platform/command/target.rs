use super::Path;

#[derive(Clone, Copy)]
pub(super) enum ClientHomeVariable {
    Codex,
    OpenClaw,
    Claude,
    ClaudeProject,
}

pub(super) fn client_home_variable(client: &str, target_path: &Path) -> Option<ClientHomeVariable> {
    let filename = target_path.file_name()?.to_str()?;
    match client {
        "codex" if filename.eq_ignore_ascii_case("config.toml") => Some(ClientHomeVariable::Codex),
        "openclaw" if filename.eq_ignore_ascii_case("mcp.json5") => {
            Some(ClientHomeVariable::OpenClaw)
        }
        "claude" if filename.eq_ignore_ascii_case(".claude.json") => {
            Some(ClientHomeVariable::Claude)
        }
        "claude" | "claude-project" if filename.eq_ignore_ascii_case(".mcp.json") => {
            Some(ClientHomeVariable::ClaudeProject)
        }
        _ => None,
    }
}
