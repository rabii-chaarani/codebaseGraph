use super::{env, PathBuf};

#[derive(Default)]
pub(in crate::client_config) struct ClientConfigEnvironment {
    #[cfg(any(not(windows), test))]
    pub(in crate::client_config) home: Option<PathBuf>,
    #[cfg(any(windows, test))]
    pub(in crate::client_config) user_profile: Option<PathBuf>,
    pub(in crate::client_config) codex_home: Option<PathBuf>,
    pub(in crate::client_config) openclaw_home: Option<PathBuf>,
}

pub(in crate::client_config) fn process_environment() -> ClientConfigEnvironment {
    ClientConfigEnvironment {
        #[cfg(any(not(windows), test))]
        home: env::var_os("HOME").map(PathBuf::from),
        #[cfg(any(windows, test))]
        user_profile: env::var_os("USERPROFILE").map(PathBuf::from),
        codex_home: env::var_os("CODEX_HOME").map(PathBuf::from),
        openclaw_home: env::var_os("OPENCLAW_HOME").map(PathBuf::from),
    }
}

#[cfg(any(windows, test))]
pub(in crate::client_config) fn windows_home(
    env: &ClientConfigEnvironment,
    lookup: impl FnOnce() -> Result<PathBuf, String>,
) -> Result<PathBuf, String> {
    super::profile::resolve_windows_profile_directory(env.user_profile.clone(), lookup)
}

#[cfg(any(not(windows), test))]
pub(in crate::client_config) fn portable_home(env: &ClientConfigEnvironment) -> PathBuf {
    env.home.clone().unwrap_or_else(|| PathBuf::from("."))
}

#[cfg(windows)]
pub(in crate::client_config) fn resolve_home(
    env: &ClientConfigEnvironment,
) -> Result<PathBuf, String> {
    windows_home(env, super::native::native_user_profile_dir)
}

#[cfg(not(windows))]
pub(in crate::client_config) fn resolve_home(
    env: &ClientConfigEnvironment,
) -> Result<PathBuf, String> {
    Ok(portable_home(env))
}
