use super::*;
impl InstallPlan {
    pub(super) fn prepare(
        request: &McpInstallRequest,
        runtime: &RepoRuntime,
    ) -> Result<Self, String> {
        let descriptor = descriptor_for(request, runtime)?;
        let endpoint = descriptor.endpoint(McpTransport::Stdio)?;
        let options = policy::options(request);
        let preflight = preflight(&descriptor, &endpoint, options.clone())?;
        Ok(Self {
            descriptor,
            endpoint,
            options,
            preflight,
        })
    }
}
fn preflight(
    descriptor: &McpServerDescriptor,
    endpoint: &McpEndpointDescriptor,
    mut options: McpClientInstallOptions,
) -> Result<Value, String> {
    options.dry_run = true;
    install_mcp_endpoint(descriptor, endpoint, &options)
}
