use crate::storage::locks::FixedControlError;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};
use {
    crate::storage::maintenance::lifecycle::admission::prepare_metadata_recovery,
    crate::storage::maintenance::lifecycle::admission::PreparedControlUpdate,
    crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata,
};

use super::super::super::control::format::is_generation_payload;
use super::super::super::memory::boxed;
use super::super::super::work::metadata::from_update;
use super::super::result::WorkResult;

pub(super) fn prepare(
    metadata: MemoryBox<PreparedPrivateMetadata>,
    recovery: PreparedControlUpdate,
    memory: &CleanupMemory,
) -> WorkResult {
    // Recovery is owned by the role that committed the intent.
    if !metadata.payload().is_some_and(is_generation_payload) {
        return Ok(None);
    }
    from_update(metadata, boxed(recovery, memory)?, None, false, memory).map(Some)
}

pub(super) fn observe(
    metadata: &PreparedPrivateMetadata,
    memory: &CleanupMemory,
) -> Result<Option<PreparedControlUpdate>, FixedControlError> {
    prepare_metadata_recovery(metadata, memory)
}
