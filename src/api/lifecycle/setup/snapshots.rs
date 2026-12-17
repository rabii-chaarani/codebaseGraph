use super::*;
impl SetupSnapshots {
    pub(super) fn capture(
        options: &LifecycleOptions,
        source_root: &Path,
        paths: &GraphStatePaths,
        instructions_path: Option<&Path>,
    ) -> Result<(Self, bool), String> {
        let state_dir_existed = paths.state_dir.exists();
        let graph_state_existed = managed_install_exists(paths);

        let config = snapshot_file(&paths.config_path)?;
        let instructions = instructions_path
            .map(|path| snapshot_file(path).map(|previous| (path.to_path_buf(), previous)))
            .transpose()?;
        let daemon_existed = paths.state_dir.join("mcp-daemon.json").exists();
        let hooks = snapshot_agent_hook_files(options, source_root)?;
        let registrations = snapshot_mcp_registration_files(options, paths)?;
        Ok((
            Self {
                state_dir_existed,
                config,
                instructions,
                daemon_existed,
                hooks,
                registrations,
            },
            graph_state_existed,
        ))
    }
}
