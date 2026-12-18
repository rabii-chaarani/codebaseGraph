use super::*;
pub(super) fn install(
    options: &LifecycleOptions,
    dry_run: bool,
    descriptor: McpServerDescriptor,
) -> Result<serde_json::Value, String> {
    let endpoint = descriptor.endpoint(McpTransport::Stdio)?;
    let install_options = options::install(options, dry_run);
    let mut preflight = install_options.clone();
    preflight.dry_run = true;
    let preflight_result = install_mcp_endpoint(&descriptor, &endpoint, &preflight)?;
    let result = if dry_run {
        preflight_result
    } else {
        install_mcp_endpoint(&descriptor, &endpoint, &install_options)?
    };
    Ok(result)
}
