use super::*;
pub(super) fn preview(
    request: &McpInstallRequest,
    runtime: &RepoRuntime,
    transport: McpTransport,
) -> Result<Option<crate::api::context::GraphInstallMcpHttpConfig>, String> {
    let http = if transport == McpTransport::HttpDaemon {
        let path = runtime.config_path.as_deref().ok_or_else(|| {
            "http-daemon transport requires an installed repository setup config".to_string()
        })?;
        Some(ensure_http_config(
            path,
            &runtime.repo_root,
            request.daemon_port,
            true,
        )?)
    } else {
        None
    };
    Ok(http)
}
