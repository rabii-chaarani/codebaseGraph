mod ready;

use super::{GenerationStats, ManagedCandidate};
use crate::error::NativeError;
use crate::storage::containment::ensure_registry_empty;
use crate::storage::managed::{
    generation::{
        bundle::validate_candidate_generation, metadata::write_generation_metadata_with_stats,
    },
    ManagedStore,
};
use crate::storage::run_workspace::RunWorkspace;

impl ManagedStore {
    pub(in crate::storage::managed::write::candidate) fn prepare_candidate<S: GenerationStats>(
        &self,
        workspace: &RunWorkspace,
        candidate: &ManagedCandidate,
        graph_summary: &S,
    ) -> Result<(), NativeError> {
        ensure_registry_empty(&self.layout.phase_workspace_root())
            .map_err(NativeError::InvalidInput)?;
        validate_candidate_generation(&candidate.paths)?;
        write_generation_metadata_with_stats(
            &candidate.paths,
            workspace.journal()?.base_generation_id,
            graph_summary.node_count(),
            graph_summary.edge_count(),
        )?;
        ready::write_prepared_marker(&candidate.paths)?;
        workspace.mark_candidate_ready()
    }
}
