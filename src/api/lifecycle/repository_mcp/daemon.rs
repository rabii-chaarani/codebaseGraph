use super::*;
pub(super) fn ensure(
    options: &LifecycleOptions,
    paths: &GraphStatePaths,
    dry_run: bool,
    needed: bool,
) -> Result<Option<serde_json::Value>, String> {
    needed
        .then(|| ensure_managed_daemon(&paths.config_path, options.mcp_daemon_port, dry_run))
        .transpose()
}
pub(super) fn local(transport: McpTransport, client: &str) -> bool {
    transport == McpTransport::HttpDaemon && (client == "all" || !manual_metadata_client(client))
}
