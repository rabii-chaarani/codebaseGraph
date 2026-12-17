use std::path::{Path, PathBuf};

const DAEMON_STATE_FILE: &str = "mcp-daemon.json";
const DAEMON_FAILURE_FILE: &str = "mcp-daemon-failure.json";
const DAEMON_LOCK_FILE: &str = "mcp-daemon.lock";

#[derive(Debug, Clone)]
pub(crate) struct McpDaemonOptions {
    pub(crate) repo_root: Option<PathBuf>,
    pub(crate) config: Option<PathBuf>,
    pub(crate) port: Option<u16>,
}

#[derive(Debug, Clone)]
pub(crate) struct McpDaemonSpec {
    pub(crate) config_path: PathBuf,
    pub(crate) repo_root: PathBuf,
    pub(crate) state_dir: PathBuf,
    pub(crate) port: u16,
    pub(crate) endpoint: String,
    pub(crate) repository_fingerprint: String,
    pub(crate) service_id: String,
    pub(super) executable: PathBuf,
}

mod binding;
mod options;
mod paths;
mod spec;
pub(super) fn parse_port(value: &str) -> Result<u16, String> {
    value
        .parse::<u16>()
        .ok()
        .filter(|port| *port != 0)
        .ok_or_else(|| "--port must be between 1 and 65535".to_string())
}
mod load;
fn required<'a>(args: &'a [String], index: usize, option: &str) -> Result<&'a str, String> {
    args.get(index + 1)
        .map(String::as_str)
        .ok_or_else(|| format!("{option} requires a value"))
}
