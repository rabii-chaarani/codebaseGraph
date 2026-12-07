use super::super::super::STAGING_ROWS_PER_BATCH;
use super::{
    CleanupMemory, MemoryBox, StagingIssue, StagingProjectionBatch, StagingProjectionCheckpoint,
};

pub(super) fn allocate(
    checkpoint: StagingProjectionCheckpoint,
    memory: &CleanupMemory,
) -> Result<MemoryBox<StagingProjectionBatch>, StagingIssue> {
    Ok(MemoryBox::new(
        StagingProjectionBatch {
            rows: [None; STAGING_ROWS_PER_BATCH],
            checkpoint,
            certificate: None,
        },
        memory,
    )?)
}
