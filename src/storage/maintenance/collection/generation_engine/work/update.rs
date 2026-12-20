use crate::storage::{
    locks::FixedControlError,
    maintenance::{
        collection::budget::{CleanupMemory, MemoryBox},
        lifecycle::admission::{
            prepare_metadata_control, PreparedControlUpdate, PreparedPrivateMetadata,
        },
    },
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
