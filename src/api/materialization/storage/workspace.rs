use super::*;
pub(super) fn stage(
    layout: &DirectLayout,
    state_dir: &Path,
    session: &DirectWriteSession,
) -> Result<RunWorkspace, String> {
    let reference_domain =
        crate::storage::maintenance::lifecycle::ownership::ReferenceDomain::direct(layout)
            .map_err(|error| error.to_string())?;
    let mut workspace = RunWorkspace::create_scoped(
        RepositoryLayout::new(state_dir)
            .state_root()
            .join("direct-runs"),
        &reference_domain,
        None,
    )
    .map_err(|error| format!("failed to create direct run workspace: {error}"))?;
    workspace
        .set_cleanup_barrier(session.phase_workspace_root())
        .map_err(|error| format!("failed to protect direct run workspace: {error}"))?;
    workspace
        .mark_phase(RunPhase::Staged, None, None)
        .map_err(|error| format!("failed to stage direct run workspace: {error}"))?;
    Ok(workspace)
}
