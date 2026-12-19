mod paths;
mod platform;
use paths::resolve_client_config_path;
#[cfg(test)]
use platform::configure_windows_command;
use platform::{process_environment, ClientConfigEnvironment};

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

pub(crate) fn default_client_config_path(
    adapter: &str,
    scope: &str,
    repo_root: &Path,
) -> Result<PathBuf, String> {
    let environment = process_environment();

    resolve_client_config_path(adapter, scope, repo_root, &environment, || {
        platform::resolve_home(&environment)
    })
}

pub(crate) fn configure_command(
    command: &mut Command,
    client: &str,
    target_path: &Path,
) -> Result<bool, String> {
    platform::configure(command, client, target_path)
}

#[cfg(test)]
mod tests;
