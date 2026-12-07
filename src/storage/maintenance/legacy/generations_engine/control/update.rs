use super::super::INSPECT;
use super::Control;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance::legacy::generations_engine::{boxed, invalid};
use crate::storage::maintenance::lifecycle::admission::{
    prepare_metadata_control, PreparedControlUpdate, PreparedPrivateMetadata,
};

pub(in super::super) fn control_update(
    metadata: &PreparedPrivateMetadata,
    control: &Control,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedControlUpdate>, FixedControlError> {
    boxed(
        prepare_metadata_control(
            &metadata.origin_scope(),
            metadata.committed().ok_or_else(invalid)?,
            &control.encode(),
            memory,
        )?,
        memory,
    )
}

pub(in super::super) fn after_leaf_unlink(
    metadata: &PreparedPrivateMetadata,
    control: &Control,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedControlUpdate>, FixedControlError> {
    let mut next = Control::decode(&control.encode())?;
    next.stage = INSPECT;
    next.index += 1;
    next.stamp = None;
    next.digest = [0; 32];
    control_update(metadata, &next, memory)
}

pub(in super::super) fn after_cache_unlink(
    metadata: &PreparedPrivateMetadata,
    control: &Control,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedControlUpdate>, FixedControlError> {
    let mut next = Control::decode(&control.encode())?;
    next.stage = INSPECT;
    next.stamp = None;
    next.parent = None;
    next.directory = None;
    control_update(metadata, &next, memory)
}
