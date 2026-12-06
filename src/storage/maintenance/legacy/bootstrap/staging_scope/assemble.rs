mod inspection;
mod scope;

use super::{controls::Controls, location::PinnedDirectories, PreparedLegacyStagingScope};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::lifecycle::admission::PreparedTargetBinding;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
    crate::storage::maintenance::collection::budget::MemoryReservation,
};

pub(super) fn boxed(
    binding: &PreparedTargetBinding,
    dirs: PinnedDirectories<'_>,
    controls: Controls,
    floor: MemoryReservation,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedLegacyStagingScope>, FixedControlError> {
    let inspected = inspection::capture(&dirs, &controls.paths, memory)?;
    let binding = duplicate_binding_boxed(binding, memory)?;
    let prepared = scope::build(dirs, controls, inspected, binding, floor);
    MemoryBox::new(prepared, memory).map_err(FixedControlError::Resource)
}

#[inline(never)]
fn duplicate_binding_boxed(
    binding: &PreparedTargetBinding,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedTargetBinding>, FixedControlError> {
    let binding = binding.duplicate(memory)?;
    MemoryBox::new(binding, memory).map_err(FixedControlError::Resource)
}
