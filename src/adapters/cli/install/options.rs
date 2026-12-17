use crate::adapters::{cli::format::mcp_install_help, required_arg};
use crate::api::McpTransport;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub(in crate::adapters::cli) struct McpInstallOptions {
    pub(in crate::adapters::cli) client: String,
    pub(in crate::adapters::cli) scope: String,
    pub(in crate::adapters::cli) name: Option<String>,
    pub(in crate::adapters::cli) config_path: Option<PathBuf>,
    pub(in crate::adapters::cli) client_config_path: Option<PathBuf>,
    pub(in crate::adapters::cli) agent_hooks: String,
    pub(in crate::adapters::cli) repo_root: Option<PathBuf>,
    pub(in crate::adapters::cli) dry_run: bool,
    pub(in crate::adapters::cli) verify: bool,
    pub(in crate::adapters::cli) transport: McpTransport,
    pub(in crate::adapters::cli) daemon_port: Option<u16>,
    pub(in crate::adapters::cli) json: bool,
    pub(in crate::adapters::cli) help: bool,
}

mod client;
mod parse;
mod paths;
mod transport;
mod values;
#[cfg(test)]
#[test]
fn block_flag_clears_json() {
    let mut options = McpInstallOptions::parse(&["--json".into()]).unwrap();
    options.apply_format("block").unwrap();
    assert!(!options.json);
    assert!(options.apply_format("text").is_err());
}
