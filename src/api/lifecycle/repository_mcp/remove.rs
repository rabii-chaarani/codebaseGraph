use super::*;
pub(in crate::api::lifecycle) fn uninstall_mcp_clients(
    mcp_client: &str,
    client_config_path: Option<&Path>,
    repo_root: &Path,
    config_path: &Path,
    server_name: &str,
    dry_run: bool,
) -> Result<Vec<serde_json::Value>, String> {
    let clients = selection::clients(mcp_client);
    clients
        .into_iter()
        .map(|client| {
            uninstall_mcp_client(
                client,
                client_config_path,
                repo_root,
                config_path,
                server_name,
                dry_run,
            )
        })
        .collect()
}
fn uninstall_mcp_client(
    client: &str,
    client_config_path: Option<&Path>,
    repo_root: &Path,
    config_path: &Path,
    server_name: &str,
    dry_run: bool,
) -> Result<serde_json::Value, String> {
    if manual(client) {
        return Ok(
            json!({"action":"skipped","reason":"manual_metadata","client":client,"server_name":server_name}),
        );
    }
    let scope = selection::scope(client, "local");
    let descriptor = build_mcp_descriptor(
        Some(server_name.to_string()),
        Some(config_path.to_path_buf()),
        Some(repo_root.to_path_buf()),
    )?;
    let target = resolve_mcp_target(
        client,
        scope,
        &descriptor,
        client_config_path.map(Path::to_path_buf),
    )?;
    remove_mcp_server(server_name, &McpClientRemovalOptions { target, dry_run })
}
pub(super) fn manual(client: &str) -> bool {
    matches!(client, "copilot-studio" | "microsoft-copilot")
}
