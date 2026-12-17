use super::*;
pub(in crate::api::lifecycle) fn ensure_managed_daemon(
    config_path: &Path,
    port: Option<u16>,
    dry_run: bool,
) -> Result<serde_json::Value, String> {
    if dry_run {
        return Ok(preview::describe(config_path, port));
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

pub(in crate::api::lifecycle) fn stop_managed_daemon(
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
    stop(config_path, remove_service)
}
fn stop(config_path: &Path, remove_service: bool) -> Result<serde_json::Value, String> {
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
