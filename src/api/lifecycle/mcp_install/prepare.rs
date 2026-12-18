use super::*;
impl InstallPlan {
    pub(super) fn prepare(
        request: &McpInstallRequest,
        runtime: &RepoRuntime,
    ) -> Result<Self, String> {
        let descriptor = descriptor_for(request, runtime)?;
        let options = policy::options(request);
        let preflight = preflight(&descriptor, options.clone())?;
        Ok(Self {
            descriptor,
            options,
            preflight,
        })
    }
}
fn preflight(
    descriptor: &McpServerDescriptor,
    mut options: McpClientInstallOptions,
) -> Result<Value, String> {
    options.dry_run = true;
    install_mcp_server(descriptor, &options)
}
