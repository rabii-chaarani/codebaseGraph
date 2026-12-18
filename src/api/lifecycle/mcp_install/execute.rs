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
        let result = install_mcp_endpoint(&self.descriptor, &self.endpoint, &self.options)
            .and_then(|payload| {
                self.reconcile_hooks(request, runtime, false)
                    .map(|hooks| (payload, hooks))
            });
        match result {
            Ok((payload, hooks)) => Ok(install_payload(payload, hooks)),
            Err(error) => Err(rollback.finish(error)),
        }
    }
    fn preview(self, request: &McpInstallRequest, runtime: &RepoRuntime) -> Result<Value, String> {
        let hooks = self.reconcile_hooks(request, runtime, true)?;
        Ok(install_payload(self.preflight, hooks))
    }
}
