mod row;

use super::super::super::{CleanupMemory, RootedDirectory, Span};
use super::{StagingIssue, StagingProjection, StagingProjectionCheckpoint};
use crate::storage::maintenance::collection::budget::MemoryBox;

impl StagingProjection {
    pub(crate) fn new(
        root: &RootedDirectory,
        name: &[u8],
        source_context: [u8; 32],
        memory: &CleanupMemory,
    ) -> Result<MemoryBox<Self>, StagingIssue> {
        let _temporary = memory.reserve(std::mem::size_of::<Self>() * 3 + 8192)?;
        let (row, _file) = row::capture(root, name)?;
        let checkpoint = StagingProjectionCheckpoint {
            row,
            source_context,
            next: 0,
            rows: 0,
            chain: [0; 32],
            previous: [Span::default(); 3],
            stage: 0,
        };
        Self::restore(root, checkpoint, source_context, memory)
    }
}
