use crate::api::context::{
    read_install_config, GraphInstallAgentHooksConfig, GraphInstallConfig,
    GraphInstallMaterializationConfig, GraphInstallMcpConfig, GraphInstallMcpHttpConfig,
    GraphInstallRefreshConfig, INSTALL_CONFIG_SCHEMA_VERSION,
};
use crate::api::lifecycle::files::read_json_file;
use crate::api::lifecycle::state::GraphStatePaths;
use crate::daemon_service::{
    repository_fingerprint, service_id, stable_daemon_port, DAEMON_TRANSPORT_VERSION,
};
use crate::storage::atomic::write_json_atomically;
use std::path::Path;
use std::{env, fs};

mod defaults;
mod persist;
mod ports;
pub(super) use defaults::setup_config_payload;
pub(super) use persist::write_setup_config;
pub(super) use ports::selected_daemon_port;
mod available;
pub(super) use available::*;
pub(super) fn daemon_endpoint_port(url: &str) -> Option<u16> {
    url.strip_prefix("http://127.0.0.1:")?
        .split('/')
        .next()?
        .parse::<u16>()
        .ok()
}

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
    env::var("CODEBASE_GRAPH_SERVER_COMMAND").unwrap_or_else(|_| "codebase-graph".to_string())
}

#[cfg(test)]
#[test]
fn reuse_port_only_without_conflicting_override() {
    assert_eq!(ports::reuse(Some(41000), None), Some(41000));
    assert_eq!(ports::reuse(Some(41000), Some(41001)), None);
    assert_eq!(ports::reuse(None, Some(41000)), None);
}
