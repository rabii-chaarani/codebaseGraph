use super::{Command, Path, PathBuf};
mod directory;
mod target;
use directory::{absolute_target_path, parent_directory};
use target::{client_home_variable, ClientHomeVariable};

pub(in crate::client_config) fn configure_windows_command<F>(
    command: &mut Command,
    client: &str,
    target_path: &Path,
    current_dir: F,
) -> Result<bool, String>
where
    F: FnOnce() -> std::io::Result<PathBuf>,
{
    let Some(home_variable) = client_home_variable(client, target_path) else {
        return Ok(false);
    };

    // Call this before the caller changes Command::current_dir. Relative selected targets are
    // projected against the original process directory while preserving their path spelling.
    let absolute_target = absolute_target_path(target_path, current_dir)?;
    let parent = parent_directory(&absolute_target)?;
    apply(command, home_variable, parent);
    Ok(true)
}

fn apply(command: &mut Command, home_variable: ClientHomeVariable, parent: &Path) {
    match home_variable {
        ClientHomeVariable::Codex => {
            command.env("CODEX_HOME", parent);
        }
        ClientHomeVariable::OpenClaw => {
            command.env("OPENCLAW_HOME", parent);
        }
        ClientHomeVariable::Claude => {
            command.env("HOME", parent);
            command.env("USERPROFILE", parent);
        }
        ClientHomeVariable::ClaudeProject => {
            command.current_dir(parent);
        }
    }
}
