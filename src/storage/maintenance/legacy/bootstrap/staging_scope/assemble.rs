mod inspection;
mod scope;

use super::{controls::Controls, location::PinnedDirectories, PreparedLegacyStagingScope};
use crate::storage::{
    locks,
    maintenance::{
        collection::budget::{CleanupMemory, MemoryBox, MemoryReservation},
        lifecycle::admission::PreparedTargetBinding,
    },
};

pub(super) fn boxed(
    binding: &PreparedTargetBinding,
    dirs: PinnedDirectories<'_>,
    controls: Controls,
    floor: MemoryReservation,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedLegacyStagingScope>, locks::FixedControlError> {
    let inspected = inspection::capture(&dirs, &controls.paths, memory)?;
    let binding = duplicate_binding_boxed(binding, memory)?;
    let prepared = scope::build(dirs, controls, inspected, binding, floor);
    MemoryBox::new(prepared, memory).map_err(locks::FixedControlError::Resource)
}

#[inline(never)]
fn duplicate_binding_boxed(
    binding: &PreparedTargetBinding,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedTargetBinding>, locks::FixedControlError> {
    let binding = binding.duplicate(memory)?;
    MemoryBox::new(binding, memory).map_err(locks::FixedControlError::Resource)
}
