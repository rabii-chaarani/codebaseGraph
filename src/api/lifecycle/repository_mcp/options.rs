use super::*;
pub(super) fn install(options: &LifecycleOptions, dry_run: bool) -> McpClientInstallOptions {
    McpClientInstallOptions {
        client: options.mcp_client.clone(),
        scope: selection::scope(&options.mcp_client, "local").into(),
        client_config_path: options.mcp_config_path.clone(),
        dry_run,
        install_method: McpInstallMode::Auto,
        existing_entry_policy: McpExistingEntryPolicy::RejectDifferent,
        legacy_server_names: Vec::new(),
    }
}
