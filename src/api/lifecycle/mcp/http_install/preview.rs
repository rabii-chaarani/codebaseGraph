use super::*;
pub(super) fn report(
    scope: &str,
    descriptor: &McpServerDescriptor,
    endpoint: &McpEndpointDescriptor,
    options: &McpClientInstallOptions,
) -> Result<serde_json::Value, String> {
    let clients = supported_mcp_clients();
    let results = clients
        .iter()
        .map(|client| {
            let mut child = options.clone();
            child.client = (*client).to_string();
            install_mcp_http_client_configuration(client, scope, descriptor, endpoint, &child)
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(json!({"results": results}))
}
