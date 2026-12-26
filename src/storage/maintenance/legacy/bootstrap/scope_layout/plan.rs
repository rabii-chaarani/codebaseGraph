use super::{charge, location, paths};
use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::bootstrap::LegacyScope;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryReservation,
};

pub(super) struct Plan {
    pub(super) location: location::Location,
    pub(super) paths: paths::Paths,
    pub(super) floor: MemoryReservation,
}

pub(super) fn build(
    target: &MaintenanceTarget,
    scope: LegacyScope<'_>,
    memory: &CleanupMemory,
) -> Result<Plan, FixedControlError> {
    let floor = charge::reserve(target, memory)?;
    let location = location::describe(target, scope, memory)?;
    let paths = paths::derive(&location)?;
    Ok(Plan {
        location,
        paths,
        floor,
    })
}
