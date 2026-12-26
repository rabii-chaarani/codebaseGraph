use super::*;
pub(super) fn install(
    options: &LifecycleOptions,
    dry_run: bool,
    descriptor: McpServerDescriptor,
) -> Result<serde_json::Value, String> {
    let install_options = options::install(options, dry_run);
    let mut preflight = install_options.clone();
    preflight.dry_run = true;
    let preflight_result = install_mcp_server(&descriptor, &preflight)?;
    let result = if dry_run {
        preflight_result
    } else {
        install_mcp_server(&descriptor, &install_options)?
    };
    Ok(result)
}
