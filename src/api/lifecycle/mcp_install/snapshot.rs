use super::*;
impl InstallPlan {
    pub(super) fn capture<'a>(
        &mut self,
        request: &McpInstallRequest,
        runtime: &'a RepoRuntime,
    ) -> Result<InstallRollback<'a>, String> {
        let config = runtime
            .config_path
            .as_deref()
            .map(|path| snapshot_file(path).map(|previous| (path, previous)))
            .transpose()?;
        let hooks = snapshot_agent_hook_files_for_selection(
            &request.agent_hooks,
            &request.client,
            &runtime.repo_root,
        )?;
        self.write_http_config(request, runtime)?;
        let registrations = snapshot_mcp_registration_files_for_request(request, &self.descriptor)?;
        Ok(InstallRollback {
            config,
            hooks,
            registrations,
            native_registration: request.client_config_path.is_none(),
        })
    }
}
