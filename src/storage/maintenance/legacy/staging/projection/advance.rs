mod frame;
mod header;
mod json;
mod resources;

use super::super::{CleanupMemory, RootedDirectory, StagingIssue};
use super::{StagingProjection, StagingProjectionBatch};
use crate::storage::maintenance::collection::budget::MemoryBox;

impl StagingProjection {
    pub(crate) fn advance(
        &mut self,
        root: &RootedDirectory,
        memory: &CleanupMemory,
        cancel: &dyn Fn() -> bool,
    ) -> Result<Option<MemoryBox<StagingProjectionBatch>>, StagingIssue> {
        if cancel() {
            return Err(StagingIssue::Cancelled);
        }
        if self.pending.is_some() {
            return Err(StagingIssue::Unknown);
        }
        if self.committed.stage == 2 {
            return Ok(None);
        }
        let _temporary = resources::reserve(memory)?;
        let batch = frame::project(root, self.committed, memory, cancel)?;
        self.pending = Some(batch.checkpoint);
        Ok(Some(batch))
    }
}
