use crate::api::context::{read_install_config, GraphInstallMcpConfig, GraphInstallMcpHttpConfig};
use crate::api::lifecycle::config::{selected_daemon_port, server_command};
use crate::api::lifecycle::state::{canonical_or_self, GraphStatePaths};
use crate::daemon_service::{
    repository_fingerprint, service_id, stable_daemon_port, DAEMON_TRANSPORT_VERSION,
};
use crate::storage::atomic::write_json_atomically;
use serde_json::json;
use std::path::Path;

pub(super) fn attach_daemon_payload(
    mut registration: serde_json::Value,
    daemon: Option<serde_json::Value>,
) -> serde_json::Value {
    if let Some(object) = registration.as_object_mut() {
        object.insert(
            "daemon".to_string(),
            daemon.unwrap_or(serde_json::Value::Null),
        );
    }
    registration
}

pub(super) fn ensure_http_config(
    config_path: &Path,
    repo_root: &Path,
    requested_port: Option<u16>,
    dry_run: bool,
) -> Result<GraphInstallMcpHttpConfig, String> {
    let mut paths = GraphStatePaths::derive(repo_root);
    paths.config_path = config_path.to_path_buf();
    let port = selected_daemon_port(&paths, repo_root, requested_port)?;
    let fingerprint = repository_fingerprint(repo_root);
    let http = GraphInstallMcpHttpConfig {
        url: format!("http://127.0.0.1:{port}/mcp"),
        service_id: service_id(&fingerprint),
        transport_version: DAEMON_TRANSPORT_VERSION.to_string(),
    };
    let mut config = read_install_config(config_path)?;
    let mcp = config.mcp.get_or_insert_with(|| GraphInstallMcpConfig {
        server_name: "codebase_graph".to_string(),
        command: vec![
            server_command(),
            "mcp".to_string(),
            "start".to_string(),
            "--config".to_string(),
            config_path.to_string_lossy().to_string(),
        ],
        http: None,
    });
    if mcp.http.as_ref().is_some_and(|current| {
        current.url == http.url
            && current.service_id == http.service_id
            && current.transport_version == http.transport_version
    }) {
        return Ok(http);
    }
    mcp.http = Some(http.clone());
    if !dry_run {
        let value = serde_json::to_value(&config).map_err(|error| error.to_string())?;
        write_json_atomically(config_path, &value).map_err(|error| {
            format!(
                "failed to persist managed MCP daemon endpoint {}: {error}",
                config_path.display()
            )
        })?;
    }
    Ok(http)
}

pub(super) fn ensure_managed_daemon(
    config_path: &Path,
    port: Option<u16>,
    dry_run: bool,
) -> Result<serde_json::Value, String> {
    if dry_run {
        let spec = match crate::daemon_service::McpDaemonSpec::from_config(config_path, port) {
            Ok(spec) => spec,
            // A first-install dry run intentionally has no config file yet.
            // Still report the daemon that would be provisioned instead of
            // turning preview into a failing read of future state.
            Err(_) => {
                let repo_root = config_path
                    .parent()
                    .and_then(Path::parent)
                    .unwrap_or_else(|| Path::new("."));
                let repo_root = canonical_or_self(repo_root);
                let port = port.unwrap_or_else(|| stable_daemon_port(&repo_root));
                let fingerprint = repository_fingerprint(&repo_root);
                return Ok(json!({
                    "action": "dry_run",
                    "endpoint": format!("http://127.0.0.1:{port}/mcp"),
                    "service_id": service_id(&fingerprint),
                    "repository_fingerprint": fingerprint,
                }));
            }
        };
        return Ok(json!({
            "action": "dry_run",
            "endpoint": spec.endpoint,
            "service_id": spec.service_id,
            "repository_fingerprint": spec.repository_fingerprint,
        }));
    }
    #[cfg(test)]
    {
        let spec = crate::daemon_service::McpDaemonSpec::from_config(config_path, port)?;
        Ok(json!({
            "action": "test_managed",
            "endpoint": spec.endpoint,
            "service_id": spec.service_id,
            "repository_fingerprint": spec.repository_fingerprint,
        }))
    }
    #[cfg(not(test))]
    {
        let options = crate::daemon_service::McpDaemonOptions {
            repo_root: None,
            config: Some(config_path.to_path_buf()),
            port,
        };
        crate::daemon_service::start_mcp_daemon(&options)
    }
}

pub(super) fn stop_managed_daemon(
    config_path: &Path,
    remove_service: bool,
    dry_run: bool,
) -> Result<serde_json::Value, String> {
    if dry_run {
        return Ok(json!({
            "action": "dry_run",
            "service_removed": remove_service,
        }));
    }
    #[cfg(test)]
    {
        let _ = config_path;
        Ok(json!({
            "action": "test_managed",
            "running": false,
            "service_removed": remove_service,
        }))
    }
    #[cfg(not(test))]
    {
        crate::daemon_service::stop_mcp_daemon(
            &crate::daemon_service::McpDaemonOptions {
                repo_root: None,
                config: Some(config_path.to_path_buf()),
                port: None,
            },
            remove_service,
        )
    }
}
