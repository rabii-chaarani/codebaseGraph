use super::{boxed, work, Action, Job, LegacyNativeWork};
use crate::storage::{
    locks::FixedControlError,
    maintenance::{
        collection::budget::{CleanupMemory, MemoryBox},
        lifecycle::admission::{PreparedControlUpdate, PreparedPrivateMetadata},
    },
};

pub(super) struct MetadataAction {
    pub(super) metadata: MemoryBox<PreparedPrivateMetadata>,
    pub(super) update: MemoryBox<PreparedControlUpdate>,
    pub(super) reset: Option<u64>,
}
pub(super) fn metadata(
    job: MemoryBox<Job>,
    metadata: MemoryBox<PreparedPrivateMetadata>,
    update: MemoryBox<PreparedControlUpdate>,
    reset: Option<u64>,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<LegacyNativeWork>>, FixedControlError> {
    let action = boxed(
        MetadataAction {
            metadata,
            update,
            reset,
        },
        memory,
    )?;
    work(job, Action::Metadata(action), memory)
}

pub(super) fn recovered_metadata(
    job: MemoryBox<Job>,
    metadata: MemoryBox<PreparedPrivateMetadata>,
    recovery: PreparedControlUpdate,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<LegacyNativeWork>>, FixedControlError> {
    self::metadata(job, metadata, boxed(recovery, memory)?, None, memory)
}
