use super::*;
impl InstallPlan {
    pub(super) fn write_http_config(
        &mut self,
        request: &McpInstallRequest,
        runtime: &RepoRuntime,
    ) -> Result<(), String> {
        if self.transport == McpTransport::HttpDaemon {
            let path = runtime
                .config_path
                .as_deref()
                .expect("HTTP config path was validated");
            ensure_http_config(path, &runtime.repo_root, request.daemon_port, false)?;
            self.descriptor = descriptor_for(request, runtime)?;
        }
        Ok(())
    }
}
