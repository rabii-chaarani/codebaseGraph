use super::super::{identity::*, probe::endpoint_port};
use super::*;
use crate::api::context::{resolve_identity_path, GraphInstallConfig};
use std::env;
impl McpDaemonSpec {
    pub(crate) fn from_config(
        config_path: &Path,
        port_override: Option<u16>,
    ) -> Result<Self, String> {
        let (config_path, repo_root, config) = load::load(config_path)?;
        let fingerprint = repository_fingerprint(&repo_root);
        let (port, service_id) =
            endpoint_settings(&config, &repo_root, &fingerprint, port_override);
        let endpoint = format!("http://127.0.0.1:{port}/mcp");
        let state_dir = config
            .state_dir
            .map(|path| resolve_identity_path(&path, Some(&config_path)))
            .transpose()?
            .unwrap_or_else(|| repo_root.join(".codebaseGraph"));
        let executable = env::current_exe()
            .map_err(|error| format!("failed to resolve codebase-graph executable: {error}"))?;
        Ok(Self {
            config_path,
            repo_root,
            state_dir,
            port,
            endpoint,
            repository_fingerprint: fingerprint,
            service_id,
            executable,
        })
    }
}
fn endpoint_settings(
    config: &GraphInstallConfig,
    repo_root: &Path,
    fingerprint: &str,
    port_override: Option<u16>,
) -> (u16, String) {
    let persisted_http = config.mcp.as_ref().and_then(|mcp| mcp.http.as_ref());
    let persisted_port = persisted_http.and_then(|http| endpoint_port(&http.url));
    let port = port_override
        .or(persisted_port)
        .unwrap_or_else(|| stable_daemon_port(repo_root));
    let service_id = persisted_http
        .map(|http| http.service_id.trim())
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| service_id(fingerprint));
    (port, service_id)
}
