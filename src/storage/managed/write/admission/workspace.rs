use crate::error::NativeError;
use crate::storage::layout::generation::{managed_generation_id, CandidateGenerationLayout};
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;
use crate::storage::managed::{write::candidate::ManagedCandidate, ManagedStore};
use crate::storage::run_workspace::RunWorkspace;

impl ManagedStore {
    pub(super) fn stage_workspace(
        &self,
        domain: &ReferenceDomain,
        base_id: Option<&str>,
    ) -> Result<(RunWorkspace, ManagedCandidate), NativeError> {
        let mut workspace = RunWorkspace::create_scoped(
            self.layout.runs_root(),
            domain,
            base_id.map(str::to_owned),
        )?;
        workspace.set_cleanup_barrier(self.layout.phase_workspace_root())?;
        let candidate = stage_candidate(&workspace)?;
        Ok((workspace, candidate))
    }
}

fn stage_candidate(workspace: &RunWorkspace) -> Result<ManagedCandidate, NativeError> {
    let generation_id = managed_generation_id();
    let paths = CandidateGenerationLayout::new(workspace.candidate_root(), &generation_id)
        .generation_paths();
    paths.ensure_root()?;
    workspace.register_candidate(generation_id.clone())?;
    Ok(ManagedCandidate {
        generation_id,
        paths,
    })
}
