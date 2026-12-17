use std::env;
use std::path::{Path, PathBuf};
pub(in crate::adapters::mcp::daemon::service) fn require_executable(
    name: &str,
) -> Result<PathBuf, String> {
    executable_in_path(name).ok_or_else(|| {
        format!(
            "platform service manager executable {name} is unavailable; refusing to fall back to stdio"
        )
    })
}

pub(in crate::adapters::mcp::daemon::service) fn executable_in_path(name: &str) -> Option<PathBuf> {
    let candidate = Path::new(name);
    if candidate.components().count() > 1 && candidate.is_file() {
        return Some(candidate.to_path_buf());
    }
    env::var_os("PATH").and_then(|paths| {
        env::split_paths(&paths)
            .map(|directory| directory.join(name))
            .find(|path| path.is_file())
    })
}
