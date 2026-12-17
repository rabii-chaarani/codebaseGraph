use crate::adapters::cli::{format::setup_help, materialization_input::MaterializeOptions};
use crate::api::McpTransport;
use std::path::PathBuf;

#[derive(Debug)]
pub(in crate::adapters::cli) struct WatchOptions {
    pub(in crate::adapters::cli) materialize: MaterializeOptions,
    pub(in crate::adapters::cli) backend: WatchBackend,
    pub(in crate::adapters::cli) poll_ms: u64,
    pub(in crate::adapters::cli) debounce_ms: u64,
    pub(in crate::adapters::cli) max_iterations: Option<usize>,
    pub(in crate::adapters::cli) once: bool,
    pub(in crate::adapters::cli) help: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::adapters::cli) enum WatchBackend {
    Auto,
    Native,
    Poll,
}

#[derive(Debug)]
pub(in crate::adapters::cli) struct SetupOptions {
    pub(in crate::adapters::cli) repo_root: Option<PathBuf>,
    pub(in crate::adapters::cli) mode: String,
    pub(in crate::adapters::cli) include_fts: bool,
    pub(in crate::adapters::cli) mcp_client: String,
    pub(in crate::adapters::cli) agent_hooks: String,
    pub(in crate::adapters::cli) mcp_config_path: Option<PathBuf>,
    pub(in crate::adapters::cli) skip_mcp_config: bool,
    pub(in crate::adapters::cli) mcp_transport: McpTransport,
    pub(in crate::adapters::cli) mcp_daemon_port: Option<u16>,
    pub(in crate::adapters::cli) dry_run: bool,
    pub(in crate::adapters::cli) instructions_target: String,
    pub(in crate::adapters::cli) help: bool,
}

mod backend;
mod flags;
mod parse;
mod selection;
mod setup;
mod setup_mcp;
mod targets;
mod values;
#[cfg(test)]
#[test]
fn daemon_port_rejects_zero() {
    assert!(setup_mcp::port("0").is_err());
    assert_eq!(setup_mcp::port("65535").unwrap(), 65535);
}
mod registration;
mod settings;
