use super::*;
impl InstallPlan {
    pub(super) fn prepare(
        request: &McpInstallRequest,
        runtime: &RepoRuntime,
    ) -> Result<Self, String> {
        let transport = request.transport.resolved();
        let http = endpoint::preview(request, runtime, transport)?;
        let descriptor = descriptor_for(request, runtime)?;
        let endpoint = match http {
            Some(http) => McpEndpointDescriptor::StreamableHttp {
                url: http.url,
                headers: BTreeMap::new(),
            },
            None => descriptor.endpoint(transport)?,
        };
        let options = policy::options(request);
        let preflight = preflight(&descriptor, &endpoint, options.clone())?;
        let hooks_require_daemon =
            !crate::agent_hooks::resolve_agent_hook_clients(&request.agent_hooks, &request.client)?
                .is_empty();
        let needs_local_daemon = policy::local(transport, &request.client, hooks_require_daemon);
        Ok(Self {
            transport,
            descriptor,
            endpoint,
            options,
            preflight,
            needs_local_daemon,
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
