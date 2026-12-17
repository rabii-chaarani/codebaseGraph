use super::*;
pub(super) fn apply(
    scope: &str,
    descriptor: &McpServerDescriptor,
    endpoint: &McpEndpointDescriptor,
    options: &McpClientInstallOptions,
) -> Result<serde_json::Value, String> {
    let clients = supported_mcp_clients();
    let snapshots = snapshot::capture(scope, descriptor)?;
    let mut results = Vec::new();
    for candidate in clients {
        let mut child = options.clone();
        child.client = (*candidate).to_string();
        match install_mcp_http_client_configuration(candidate, scope, descriptor, endpoint, &child)
        {
            Ok(result) => results.push(result),
            Err(error) => {
                for (path, previous) in &snapshots {
                    let _ = restore_file(path, previous.as_deref());
                }
                return Err(format!(
                    "HTTP MCP registration failed for {candidate}; all prior file changes were rolled back: {error}"
                ));
            }
        }
    }
    Ok(json!({"results": results}))
}
