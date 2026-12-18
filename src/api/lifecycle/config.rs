use crate::api::context::{
    GraphInstallAgentHooksConfig, GraphInstallConfig, GraphInstallMaterializationConfig,
    GraphInstallMcpConfig, GraphInstallRefreshConfig, INSTALL_CONFIG_SCHEMA_VERSION,
};
use crate::api::lifecycle::files::read_json_file;
use crate::api::lifecycle::state::GraphStatePaths;
use crate::storage::atomic::write_json_atomically;
use std::path::Path;
use std::{env, fs};

mod defaults;
mod persist;
pub(super) use defaults::setup_config_payload;
pub(super) use persist::write_setup_config;
pub(super) fn json_file_would_change(
    path: &Path,
    payload: &serde_json::Value,
) -> Result<bool, String> {
    if !path.exists() {
        return Ok(true);
    }
    Ok(read_json_file(path)? != *payload)
}

pub(super) fn server_command() -> String {
    env::var("CODEBASE_GRAPH_SERVER_COMMAND").unwrap_or_else(|_| {
        env::current_exe()
            .expect("running executable must be available")
            .to_string_lossy()
            .into_owned()
    })
}

pub(super) fn require_stdio(path: &Path) -> Result<(), String> {
    if path.exists()
        && read_json_file(path)?
            .pointer("/mcp/http")
            .is_some_and(|v| !v.is_null())
    {
        return Err("Legacy MCP daemon configuration found. Run codebase-graph mcp migrate --dry-run first.".into());
    }
    Ok(())
}
