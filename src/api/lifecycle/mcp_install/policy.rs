use super::*;
pub(super) fn options(request: &McpInstallRequest) -> McpClientInstallOptions {
    McpClientInstallOptions {
        client: request.client.clone(),
        scope: request.scope.clone(),
        client_config_path: request.client_config_path.clone(),
        dry_run: request.dry_run,
        install_method: McpInstallMode::Auto,
        existing_entry_policy: McpExistingEntryPolicy::Replace,
        legacy_server_names: Vec::new(),
    }
}
pub(super) fn local(transport: McpTransport, client: &str, hooks_require_daemon: bool) -> bool {
    hooks_require_daemon
        || (transport == McpTransport::HttpDaemon
            && (client == "all" || !manual_metadata_client(client)))
}
