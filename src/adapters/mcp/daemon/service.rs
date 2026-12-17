pub(super) mod commands;
pub(super) mod render;
pub(super) mod status;

use super::McpDaemonSpec;
use super::STOP_TIMEOUT;
use std::path::PathBuf;
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub(super) enum PlatformService {
    Launchd { spec: McpDaemonSpec, path: PathBuf },
    Systemd { spec: McpDaemonSpec, path: PathBuf },
    TaskScheduler { spec: McpDaemonSpec, path: PathBuf },
}

#[cfg(unix)]
fn effective_user_id() -> u32 {
    unsafe { libc::geteuid() }
}

#[cfg(not(unix))]
fn effective_user_id() -> u32 {
    0
}
mod inspect;
mod manifest;
mod operations;
mod selection;
