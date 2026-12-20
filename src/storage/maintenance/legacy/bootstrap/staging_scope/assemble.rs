mod inspection;
mod scope;

use super::{controls::Controls, location::PinnedDirectories, PreparedLegacyStagingScope};
use crate::storage::{
    locks::FixedControlError as Error,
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
) -> Result<MemoryBox<PreparedLegacyStagingScope>, Error> {
    let inspected = inspection::capture(&dirs, &controls.paths, memory)?;
    let binding = duplicate_binding_boxed(binding, memory)?;
    let prepared = scope::build(dirs, controls, inspected, binding, floor);
    MemoryBox::new(prepared, memory).map_err(Error::Resource)
}

#[inline(never)]
fn duplicate_binding_boxed(
    binding: &PreparedTargetBinding,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedTargetBinding>, Error> {
    let binding = binding.duplicate(memory)?;
    MemoryBox::new(binding, memory).map_err(Error::Resource)
}
