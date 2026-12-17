use super::*;
impl InstallPlan {
    pub(super) fn run(
        mut self,
        request: &McpInstallRequest,
        runtime: &RepoRuntime,
    ) -> Result<Value, String> {
        if request.dry_run {
            return self.preview(request, runtime);
        }
        let rollback = self.capture(request, runtime)?;
        let daemon = self
            .start_daemon(request.daemon_port, false)
            .inspect_err(|_| {
                let _ = rollback.restore_config();
            })?;
        let result = install_mcp_endpoint(&self.descriptor, &self.endpoint, &self.options)
            .and_then(|payload| {
                self.reconcile_hooks(request, runtime, false)
                    .map(|hooks| (payload, hooks))
            });
        match result {
            Ok((payload, hooks)) => Ok(install_payload(payload, daemon, hooks)),
            Err(error) => Err(rollback.finish(
                error,
                daemon.as_ref(),
                self.descriptor.setup_config_path.as_deref(),
            )),
        }
    }
    fn preview(self, request: &McpInstallRequest, runtime: &RepoRuntime) -> Result<Value, String> {
        let daemon = self.start_daemon(request.daemon_port, true)?;
        let hooks = self.reconcile_hooks(request, runtime, true)?;
        Ok(install_payload(self.preflight, daemon, hooks))
    }
}
