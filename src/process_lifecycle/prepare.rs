use super::*;
impl PreparedChild {
    pub fn prepare(mut spec: SpawnSpec) -> Result<Self, String> {
        resolve::paths(&mut spec)?;
        let workspace_startup =
            crate::storage::maintenance::lifecycle::controls::WorkspaceStartupBinding::discover(
                &spec.workspace,
            )
            .map_err(err)?;
        let _parent_startup = workspace_startup
            .as_ref()
            .map(|binding| binding.acquire())
            .transpose()
            .map_err(err)?;

        let descriptor = workdir::create(&spec)?;
        let dir = descriptor.lifecycle_dir.clone();
        write_json(
            &dir.join("launch.json"),
            &Launch {
                spec: spec.clone(),
                descriptor,
                workspace_startup,
            },
        )?;
        let guardian = launch::spawn(&spec, &dir)?;
        Self::ready(guardian, &spec, &dir)
    }
}
