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
    let paths = paths(target);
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

fn paths(target: &MaintenanceTarget) -> [Option<&Path>; 6] {
    [
        Some(target.repository_root.as_path()),
        Some(target.state_root.as_path()),
        target.storage_root.as_deref(),
        target.config_path.as_deref(),
        target
            .direct_pair
            .as_ref()
            .map(|pair| pair.database.as_path()),
        target
            .direct_pair
            .as_ref()
            .map(|pair| pair.manifest.as_path()),
    ]
}
