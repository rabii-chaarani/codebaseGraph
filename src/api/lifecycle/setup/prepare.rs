use super::*;
impl<'a> SetupPlan<'a> {
    pub(super) fn prepare(
        options: &'a LifecycleOptions,
        source_root: &'a Path,
    ) -> Result<Self, String> {
        let paths = GraphStatePaths::derive(source_root);
        reject_state_dir_root(source_root)?;
        super::super::config::require_stdio(&paths.config_path)?;
        crate::agent_hooks::resolve_agent_hook_clients(&options.agent_hooks, &options.mcp_client)?;
        let materialize_options = materialize(options, source_root, &paths);
        let config_payload = setup_config_payload(&paths, source_root);
        let instructions_path = instruction_target_path(source_root, &options.instructions_target)?;

        let (before, graph_state_existed) =
            SetupSnapshots::capture(options, source_root, &paths, instructions_path.as_deref())?;
        Ok(Self {
            options,
            source_root,
            paths,
            materialize_options,
            config_payload,
            instructions_path,
            graph_state_existed,
            before,
        })
    }
}
pub(super) fn materialize(
    options: &LifecycleOptions,
    source_root: &Path,
    paths: &GraphStatePaths,
) -> MaterializeOptions {
    MaterializeOptions {
        source_root: Some(source_root.to_path_buf()),
        config: Some(paths.config_path.clone()),
        mode: options.mode.clone(),
        include_fts: options.include_fts,
        use_git: true,
        ..MaterializeOptions::default()
    }
}
