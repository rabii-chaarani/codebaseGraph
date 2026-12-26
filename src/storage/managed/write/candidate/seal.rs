mod payload_sync;
mod ready;

use self::{payload_sync::sync_candidate_payloads, ready::write_prepared_marker};
use super::{GenerationStats, ManagedCandidate};
use crate::error::NativeError;
use crate::storage::managed::{
    generation::metadata::write_generation_metadata_with_stats, ManagedStore,
};
use crate::storage::run_workspace::RunWorkspace;

impl ManagedStore {
    pub(in crate::storage::managed::write::candidate) fn prepare_candidate<S: GenerationStats>(
        &self,
        workspace: &RunWorkspace,
        candidate: &ManagedCandidate,
        graph_summary: &S,
    ) -> Result<(), NativeError> {
        sync_candidate_payloads(&candidate.paths, &self.layout.phase_workspace_root())?;
        write_generation_metadata_with_stats(
            &candidate.paths,
            workspace.journal()?.base_generation_id,
            graph_summary.node_count(),
            graph_summary.edge_count(),
        )?;
        write_prepared_marker(&candidate.paths)?;
        workspace.mark_candidate_ready()
    }
}
