#[cfg(any(windows, test))]
mod command;
#[cfg(windows)]
mod native;
mod paths;
mod profile;
#[cfg(any(windows, test))]
use command::configure_windows_command;
#[cfg(windows)]
use native::native_user_profile_dir;
use paths::resolve_client_config_path;

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Default)]
struct ClientConfigEnvironment {
    home: Option<PathBuf>,
    user_profile: Option<PathBuf>,
    codex_home: Option<PathBuf>,
    openclaw_home: Option<PathBuf>,
}

fn process_environment() -> ClientConfigEnvironment {
    #[cfg(windows)]
    let home = None;
    #[cfg(not(windows))]
    let home = env::var_os("HOME").map(PathBuf::from);

    ClientConfigEnvironment {
        home,
        user_profile: env::var_os("USERPROFILE").map(PathBuf::from),
        codex_home: env::var_os("CODEX_HOME").map(PathBuf::from),
        openclaw_home: env::var_os("OPENCLAW_HOME").map(PathBuf::from),
    }
}

pub(crate) fn default_client_config_path(
    adapter: &str,
    scope: &str,
    repo_root: &Path,
) -> Result<PathBuf, String> {
    let environment = process_environment();

    #[cfg(windows)]
    {
        resolve_client_config_path(
            adapter,
            scope,
            repo_root,
            &environment,
            true,
            native_user_profile_dir,
        )
    }

    #[cfg(not(windows))]
    {
        resolve_client_config_path(adapter, scope, repo_root, &environment, false, || {
            Err("native Windows user profile lookup is unavailable".to_string())
        })
    }
}

pub(crate) fn configure_command(
    command: &mut Command,
    client: &str,
    target_path: &Path,
) -> Result<bool, String> {
    #[cfg(windows)]
    {
        configure_windows_command(command, client, target_path, env::current_dir)
    }

    #[cfg(not(windows))]
    {
        let _ = (command, client, target_path);
        Ok(true)
    }
}

#[cfg(test)]
mod tests;
