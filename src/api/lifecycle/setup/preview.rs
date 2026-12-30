use super::*;
impl SetupPlan<'_> {
    pub(super) fn preview(&self) -> Result<SetupChanges, String> {
        let request = build_request(&self.materialize_options)?;
        let materialization = dry_run_materialization_payload(&request, &self.paths)?;
        let config_action =
            if json_file_would_change(&self.paths.config_path, &self.config_payload)? {
                "dry_run"
            } else {
                "unchanged"
            };
        let instructions = json!({
            "action": if self.instructions_path.is_some() { "dry_run" } else { "skipped" },
            "path": self.instructions_path.as_ref().map(|path| path.to_string_lossy().to_string()),
        });
        let mcp_config = setup_mcp_config(self.options, &self.paths, true)?;
        let agent_hooks = reconcile_agent_hooks_for_lifecycle(self.options, &self.paths, true)?;
        Ok(SetupChanges {
            config_action,
            instructions,
            mcp_config,
            agent_hooks,
            materialization,
        })
    }
}
