use super::*;
pub(in crate::api::lifecycle) fn selected_daemon_port(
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
    if let Some(port) = reuse(persisted, requested) {
        return Ok(port);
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
pub(super) fn reuse(persisted: Option<u16>, requested: Option<u16>) -> Option<u16> {
    persisted.filter(|&port| requested.is_none() || requested == Some(port))
}
