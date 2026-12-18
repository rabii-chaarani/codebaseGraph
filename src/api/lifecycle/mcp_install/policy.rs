use super::*;
pub(super) fn options(request: &McpInstallRequest) -> McpClientInstallOptions {
    McpClientInstallOptions {
        client: request.client.clone(),
        scope: request.scope.clone(),
        client_config_path: request.client_config_path.clone(),
        dry_run: request.dry_run,
        install_method: McpInstallMode::Auto,
        existing_entry_policy: McpExistingEntryPolicy::RejectDifferent,
        legacy_server_names: Vec::new(),
    }
}
