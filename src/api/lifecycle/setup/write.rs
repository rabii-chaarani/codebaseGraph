use super::*;
impl SetupPlan<'_> {
    fn reuse_legacy(&self) -> bool {
        self.graph_state_existed && !crate::api::syntax_v6()
    }
    pub(super) fn write(&self) -> Result<SetupChanges, String> {
        let config_action = write_setup_config(&self.paths, self.source_root)?;
        if self.options.agent_hooks == "none" {
            preserve_agent_hooks_config(&self.paths.config_path, self.before.config.as_deref())?;
        }
        let instructions = upsert_instruction_block(
            self.source_root,
            &self.options.instructions_target,
            &self.paths.config_path,
        )?;
        let mode = &self.materialize_options.mode;
        let materialization = if self.reuse_legacy() {
            existing_graph_materialization_payload(mode, &self.paths)
        } else {
            let (_, response) = execute_materialization(&self.materialize_options)?;
            materialization_payload(&response, mode, &self.paths)
        };
        let mcp_config = setup_mcp_config(self.options, &self.paths, false)?;
        let agent_hooks = reconcile_agent_hooks_for_lifecycle(self.options, &self.paths, false)?;
        Ok(SetupChanges {
            config_action,
            instructions,
            mcp_config,
            agent_hooks,
            materialization,
        })
    }
}
