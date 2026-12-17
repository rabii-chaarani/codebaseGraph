use super::*;
pub(super) fn install_mcp_http_client_configuration(
    client: &str,
    scope: &str,
    descriptor: &McpServerDescriptor,
    endpoint: &McpEndpointDescriptor,
    options: &McpClientInstallOptions,
) -> Result<serde_json::Value, String> {
    let target = resolve_mcp_target(
        client,
        scope,
        descriptor,
        options.client_config_path.clone(),
    )?;
    if target.locality == McpTargetLocality::Manual {
        return Ok(manual::payload(client, &target, descriptor, options));
    }
    let path = file::path(client, &target)?;
    let rendered = file::render(&path, &target, descriptor, endpoint, options)?;
    Ok(result::payload(
        &target,
        path,
        descriptor,
        endpoint,
        options.dry_run,
        rendered,
    ))
}
