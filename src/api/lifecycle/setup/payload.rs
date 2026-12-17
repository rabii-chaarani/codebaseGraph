use super::*;
impl SetupPlan<'_> {
    pub(super) fn payload(&self, changes: SetupChanges) -> Value {
        let paths = &self.paths;
        let runtime = resolved_install_runtime(self.source_root);
        let materialization = changes.materialization;
        let mut payload = json!({
                    "ok": true,
                    "repo_root": self.source_root,
                    "repo_name": paths.repo_name,
                    "state_dir": paths.state_dir,
        });
        paths::attach(&mut payload, paths, runtime.as_ref().ok());
        storage::attach(&mut payload, paths, runtime.as_ref().ok());
        payload["config_action"] = json!(changes.config_action);
        payload["mcp_config"] = changes.mcp_config;
        payload["agent_hooks"] = changes.agent_hooks;
        payload["instructions"] = changes.instructions;
        summary::attach(&mut payload, materialization);
        payload
    }
}
