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

pub(super) fn setup_config_payload(
    paths: &GraphStatePaths,
    repo_root: &Path,
    daemon_port: u16,
) -> serde_json::Value {
    let fingerprint = repository_fingerprint(repo_root);
    serde_json::to_value(GraphInstallConfig {
        schema_version: Some(INSTALL_CONFIG_SCHEMA_VERSION),
        repo_root: Some(repo_root.to_path_buf()),
        repo_name: Some(paths.repo_name.clone()),
        state_dir: Some(paths.state_dir.clone()),
        storage_root: Some(paths.state_dir.join("storage")),
        database_path: None,
        manifest_path: None,
        ontology_version: Some("code_ontology_v1".to_string()),
        package_version: Some(env!("CARGO_PKG_VERSION").to_string()),
        materialization: GraphInstallMaterializationConfig::default(),
        refresh: GraphInstallRefreshConfig::default(),
        agent_hooks: Some(GraphInstallAgentHooksConfig {
            format_version: 1,
            policy: "advisory".to_string(),
            installed_clients: Vec::new(),
        }),
        mcp: Some(GraphInstallMcpConfig {
            server_name: "codebase_graph".to_string(),
            command: vec![
                server_command(),
                "mcp".to_string(),
                "start".to_string(),
                "--config".to_string(),
                paths.config_path.to_string_lossy().to_string(),
            ],
            http: Some(GraphInstallMcpHttpConfig {
                url: format!("http://127.0.0.1:{daemon_port}/mcp"),
                service_id: service_id(&fingerprint),
                transport_version: DAEMON_TRANSPORT_VERSION.to_string(),
            }),
        }),
    })
    .expect("managed install config should serialize")
}

pub(super) fn selected_daemon_port(
    paths: &GraphStatePaths,
    repo_root: &Path,
    requested: Option<u16>,
) -> Result<u16, String> {
    let persisted = paths
        .config_path
        .exists()
        .then(|| read_install_config(&paths.config_path))
        .transpose()?
        .and_then(|config| config.mcp)
        .and_then(|mcp| mcp.http)
        .and_then(|http| daemon_endpoint_port(&http.url));
    match requested {
        None => {
            if let Some(port) = persisted {
                return Ok(port);
            }
        }
        Some(port) if Some(port) == persisted => {
            return Ok(port);
        }
        Some(_) => {}
    }
    let first = requested.unwrap_or_else(|| stable_daemon_port(repo_root));
    #[cfg(test)]
    {
        Ok(first)
    }
    #[cfg(not(test))]
    {
        select_available_daemon_port(first, requested, |candidate| {
            std::net::TcpListener::bind(("127.0.0.1", candidate))
                .map(drop)
                .map_err(|error| error.to_string())
        })
    }
}

pub(super) fn select_available_daemon_port(
    first: u16,
    requested: Option<u16>,
    mut probe: impl FnMut(u16) -> Result<(), String>,
) -> Result<u16, String> {
    if let Some(candidate) = requested {
        return probe(candidate).map(|()| candidate).map_err(|error| {
            format!("requested MCP daemon port {candidate} is unavailable: {error}")
        });
    }
    for offset in 0..128_u16 {
        let candidate = 41_000 + ((first - 41_000 + offset) % 8_000);
        if probe(candidate).is_ok() {
            return Ok(candidate);
        }
    }
    Err("no loopback port is available for the managed MCP daemon".to_string())
}

pub(super) fn daemon_endpoint_port(url: &str) -> Option<u16> {
    url.strip_prefix("http://127.0.0.1:")?
        .split('/')
        .next()?
        .parse::<u16>()
        .ok()
}

pub(super) fn write_setup_config(
    paths: &GraphStatePaths,
    repo_root: &Path,
    daemon_port: u16,
) -> Result<&'static str, String> {
    let mut payload = setup_config_payload(paths, repo_root, daemon_port);
    let mut action = "created";
    if paths.config_path.exists() {
        let previous = read_json_file(&paths.config_path)?;
        // Keep the prior ownership record long enough for lifecycle
        // reconciliation to remove deselected managed handlers. The
        // reconciler then writes the desired replacement set atomically.
        if let Some(agent_hooks) = previous.get("agent_hooks") {
            payload["agent_hooks"] = agent_hooks.clone();
        }
        if previous == payload {
            return Ok("unchanged");
        }
        action = "updated";
    }
    if let Some(parent) = paths.config_path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            format!(
                "failed to create config directory {}: {error}",
                parent.display()
            )
        })?;
    }
    write_json_atomically(&paths.config_path, &payload).map_err(|error| {
        format!(
            "failed to write install config {} atomically: {error}",
            paths.config_path.display()
        )
    })?;
    Ok(action)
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
