use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance::legacy::generations_engine::{
    control::Control, control_update, INSPECT,
};
use crate::storage::maintenance::lifecycle::admission::{
    PreparedControlUpdate, PreparedPrivateMetadata,
};

pub(super) fn update(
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
