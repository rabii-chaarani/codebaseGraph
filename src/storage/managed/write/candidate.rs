mod seal;

use super::ManagedWriteSession;
use crate::error::NativeError;
use crate::storage::layout::generation::GenerationPaths;

pub(crate) trait GenerationStats {
    fn node_count(&self) -> usize;
    fn edge_count(&self) -> usize;
}

impl GenerationStats for crate::protocol::GraphSummary {
    fn node_count(&self) -> usize {
        self.node_count
    }

    fn edge_count(&self) -> usize {
        self.edge_count
    }
}

#[derive(Debug, Clone)]
pub(crate) struct ManagedCandidate {
    pub generation_id: String,
    pub paths: GenerationPaths,
}

impl ManagedCandidate {
    pub(crate) fn paths(&self) -> &GenerationPaths {
        &self.paths
    }
}

impl ManagedWriteSession {
    pub(crate) fn mark_ready_with_stats<S: GenerationStats>(
        &mut self,
        graph_summary: &S,
    ) -> Result<(), NativeError> {
        self.store.prepare_candidate(
            self.workspace.as_ref().ok_or_else(|| {
                NativeError::InvalidInput("managed write session already finished".to_string())
            })?,
            &self.candidate,
            graph_summary,
        )?;
        self.ready = true;
        Ok(())
    }
}
