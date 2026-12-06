use crate::storage::locks::FixedControlError;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};
use {
    crate::storage::maintenance::lifecycle::admission::prepare_metadata_control,
    crate::storage::maintenance::lifecycle::admission::PreparedControlUpdate,
    crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata,
};

use super::super::errors::changed;
use super::super::memory::boxed;

pub(in crate::storage::maintenance::collection::generation_engine) fn update(
    metadata: &PreparedPrivateMetadata,
    bytes: &[u8],
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedControlUpdate>, FixedControlError> {
    boxed(
        prepare_metadata_control(
            &metadata.origin_scope(),
            metadata.committed().ok_or_else(changed)?,
            bytes,
            memory,
        )?,
        memory,
    )
}
