#[cfg(any(windows, test))]
mod profile;
use super::{env, Command, Path, PathBuf};
#[cfg(any(windows, test))]
mod command;
#[cfg(windows)]
mod native;
#[cfg(any(windows, test))]
pub(super) use command::configure_windows_command;

mod environment;
#[cfg(test)]
pub(super) use environment::{portable_home, windows_home};
pub(super) use environment::{process_environment, resolve_home, ClientConfigEnvironment};

#[cfg(windows)]
pub(super) fn configure(
    command: &mut Command,
    client: &str,
    target: &Path,
) -> Result<bool, String> {
    configure_windows_command(command, client, target, env::current_dir)
}

#[cfg(not(windows))]
pub(super) fn configure(_: &mut Command, _: &str, _: &Path) -> Result<bool, String> {
    Ok(true)
}
