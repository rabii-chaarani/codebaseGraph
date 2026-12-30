use super::*;
impl SetupSnapshots {
    pub(super) fn capture(
        options: &LifecycleOptions,
        source_root: &Path,
        paths: &GraphStatePaths,
        instructions_path: Option<&Path>,
    ) -> Result<Self, String> {
        let config = snapshot_file(&paths.config_path)?;
        let instructions = instructions_path
            .map(|path| snapshot_file(path).map(|previous| (path.to_path_buf(), previous)))
            .transpose()?;
        let hooks = snapshot_agent_hook_files(options, source_root)?;
        let registrations = snapshot_mcp_registration_files(options, paths)?;
        Ok(Self {
            config,
            instructions,
            hooks,
            registrations,
        })
    }
}
