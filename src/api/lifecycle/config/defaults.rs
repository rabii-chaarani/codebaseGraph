use super::*;
pub(in crate::api::lifecycle) fn setup_config_payload(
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
        mcp: Some(server(paths, daemon_port, &fingerprint)),
    })
    .expect("managed install config should serialize")
}
fn server(paths: &GraphStatePaths, daemon_port: u16, fingerprint: &str) -> GraphInstallMcpConfig {
    GraphInstallMcpConfig {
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
            service_id: service_id(fingerprint),
            transport_version: DAEMON_TRANSPORT_VERSION.to_string(),
        }),
    }
}
