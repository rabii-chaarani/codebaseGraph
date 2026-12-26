mod attempt;
mod complete;

use super::{candidate::GenerationStats, ManagedWriteSession};
use crate::error::NativeError;
use crate::storage::managed::reports::ManagedPublication;

impl ManagedWriteSession {
    pub(crate) fn publish_with_stats_typed<S: GenerationStats>(
        &mut self,
        graph_summary: &S,
    ) -> Result<ManagedPublication, NativeError> {
        if !self.ready {
            self.mark_ready_with_stats(graph_summary)
                .map_err(|error| self.abort_after_error(error))?;
        }
        let workspace = self.take_workspace()?;
        self.publish_workspace(workspace)
    }
}
