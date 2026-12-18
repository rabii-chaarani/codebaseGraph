use super::*;
use crate::api::context::{
    GraphInstallAgentHooksConfig, GraphInstallConfig, GraphInstallMaterializationConfig,
    GraphInstallMcpConfig, GraphInstallRefreshConfig, INSTALL_CONFIG_SCHEMA_VERSION,
};
pub(in crate::api::lifecycle) fn setup_config_payload(
    paths: &GraphStatePaths,
    repo_root: &Path,
) -> serde_json::Value {
    serde_json::to_value(GraphInstallConfig {
        query_execution: None,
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
        mcp: Some(server(paths)),
    })
    .expect("managed install config should serialize")
}
fn server(paths: &GraphStatePaths) -> GraphInstallMcpConfig {
    GraphInstallMcpConfig {
        server_name: "codebase_graph".to_string(),
        command: vec![
            server_command(),
            "mcp".to_string(),
            "start".to_string(),
            "--config".to_string(),
            paths.config_path.to_string_lossy().to_string(),
        ],
    }
}
