use super::*;
impl InstallPlan {
    pub(super) fn reconcile_hooks(
        &self,
        request: &McpInstallRequest,
        runtime: &RepoRuntime,
        dry_run: bool,
    ) -> Result<Value, String> {
        reconcile_agent_hooks_for_mcp_install(
            &request.agent_hooks,
            &request.client,
            &runtime.repo_root,
            runtime.config_path.as_deref(),
            dry_run,
            true,
            Some(&self.descriptor.command),
        )
    }
}
