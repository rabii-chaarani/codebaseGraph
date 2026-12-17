use super::*;
pub(super) fn install(
    options: &LifecycleOptions,
    paths: &GraphStatePaths,
    dry_run: bool,
    hooks_require_daemon: bool,
    descriptor: McpServerDescriptor,
) -> Result<serde_json::Value, String> {
    let transport = options.mcp_transport.resolved();
    let endpoint = descriptor.endpoint(transport)?;
    let install_options = options::install(options, dry_run);
    let mut preflight = install_options.clone();
    preflight.dry_run = true;
    let preflight_result = install_mcp_endpoint(&descriptor, &endpoint, &preflight)?;
    let local = daemon::local(transport, &options.mcp_client);
    let daemon = daemon::ensure(options, paths, dry_run, local || hooks_require_daemon)?;
    let result = if dry_run {
        preflight_result
    } else {
        install_mcp_endpoint(&descriptor, &endpoint, &install_options)?
    };
    Ok(attach_daemon_payload(result, daemon))
}
