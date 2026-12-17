use super::profile::resolve_windows_profile_directory;
use super::{ClientConfigEnvironment, Path, PathBuf};
mod adapter;

pub(super) fn resolve_client_config_path<F>(
    adapter: &str,
    scope: &str,
    repo_root: &Path,
    environment: &ClientConfigEnvironment,
    windows: bool,
    native_profile: F,
) -> Result<PathBuf, String>
where
    F: FnOnce() -> Result<PathBuf, String>,
{
    if let Some(path) = adapter::repository_config_path(adapter, scope, repo_root) {
        return Ok(path);
    }
    if let Some(path) = client_override(adapter, scope, environment) {
        return Ok(path);
    }
    let home = if windows {
        resolve_windows_profile_directory(environment.user_profile.clone(), native_profile)?
    } else {
        environment
            .home
            .clone()
            .unwrap_or_else(|| PathBuf::from("."))
    };

    Ok(adapter::user_config_path(adapter, home))
}

fn client_override(
    adapter: &str,
    scope: &str,
    environment: &ClientConfigEnvironment,
) -> Option<PathBuf> {
    match adapter {
        "codex" if scope == "user" => Some(environment.codex_home.as_ref()?.join("config.toml")),
        "openclaw" => Some(environment.openclaw_home.as_ref()?.join("mcp.json5")),
        _ => None,
    }
}
