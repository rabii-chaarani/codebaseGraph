use super::capture::capture;
use super::*;
pub(in crate::api::lifecycle) fn snapshot_mcp_registration_files(
    options: &LifecycleOptions,
    paths: &GraphStatePaths,
) -> Result<BTreeMap<PathBuf, Option<Vec<u8>>>, String> {
    if options.skip_mcp_config || options.mcp_client == "none" {
        return Ok(BTreeMap::new());
    }
    let descriptor = server::descriptor(paths)?;
    capture(
        &options.mcp_client,
        "local",
        &descriptor,
        options.mcp_config_path.as_deref(),
    )
}
pub(in crate::api::lifecycle) fn snapshot_mcp_registration_files_for_request(
    request: &McpInstallRequest,
    descriptor: &McpServerDescriptor,
) -> Result<BTreeMap<PathBuf, Option<Vec<u8>>>, String> {
    if request.client == "all" && request.client_config_path.is_some() {
        return Ok(BTreeMap::new());
    }
    capture(
        &request.client,
        &request.scope,
        descriptor,
        request.client_config_path.as_deref(),
    )
}
