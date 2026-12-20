mod length;

use super::{
    BoundConfiguration, CleanupMemory, MaintenanceTarget, MemoryReservation, ProjectionFailure,
};
use crate::storage::maintenance::inspection::projection::path_charge;
use std::path::Path;

pub(super) fn reserve(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Result<MemoryReservation, ProjectionFailure> {
    let paths = crate::storage::inventory::target_paths(target);
    for path in paths.into_iter().flatten() {
        length::check(path)?;
    }
    let bytes = path_charge(
        paths.into_iter().flatten(),
        24,
        std::mem::size_of::<BoundConfiguration>(),
    )?;
    Ok(memory.reserve(bytes)?)
}
