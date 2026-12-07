use super::super::super::{recheck, CleanupMemory, RootedDirectory};
use super::{StagingIssue, StagingProjection, StagingProjectionCheckpoint};
use crate::storage::maintenance::collection::budget::MemoryBox;

impl StagingProjection {
    pub(crate) fn restore(
        root: &RootedDirectory,
        checkpoint: StagingProjectionCheckpoint,
        source_context: [u8; 32],
        memory: &CleanupMemory,
    ) -> Result<MemoryBox<Self>, StagingIssue> {
        let floor = memory.reserve(std::mem::size_of::<Self>() * 3 + 8192)?;
        if checkpoint.source_context != source_context || checkpoint.row.parent != root.identity() {
            return Err(StagingIssue::Changed);
        }
        recheck(
            checkpoint.row.stamp,
            &root
                .open_readonly_file(&checkpoint.row.name[..usize::from(checkpoint.row.name_len)])?,
        )?;
        MemoryBox::new(
            Self {
                committed: checkpoint,
                pending: None,
                _floor: floor,
            },
            memory,
        )
        .map_err(StagingIssue::Resource)
    }
}
