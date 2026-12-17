use super::*;
pub(in crate::api::lifecycle) fn ensure_http_config(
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
    let mcp = config.mcp.get_or_insert_with(|| defaults(config_path));
    if mcp.http.as_ref().is_some_and(|current| {
        current.url == http.url
            && current.service_id == http.service_id
            && current.transport_version == http.transport_version
    }) {
        return Ok(http);
    }
    mcp.http = Some(http.clone());
    if !dry_run {
        persist::persist(config_path, &config)?;
    }
    Ok(http)
}
fn defaults(config_path: &Path) -> GraphInstallMcpConfig {
    GraphInstallMcpConfig {
        server_name: "codebase_graph".to_string(),
        command: vec![
            server_command(),
            "mcp".to_string(),
            "start".to_string(),
            "--config".to_string(),
            config_path.to_string_lossy().to_string(),
        ],
        http: None,
    }
}
