use super::*;
pub(super) fn selected(requested: Option<&str>) -> &str {
    requested.unwrap_or("all")
}
pub(super) fn remove(
    request: &RepositoryLifecycleRequest,
    repo_root: &Path,
    config_path: &Path,
    server_name: &str,
    dry_run: bool,
) -> Result<Vec<serde_json::Value>, String> {
    uninstall_mcp_clients(
        selected(request.mcp_client.as_deref()),
        request.mcp_config_path.as_deref(),
        repo_root,
        config_path,
        server_name,
        dry_run,
    )
}
