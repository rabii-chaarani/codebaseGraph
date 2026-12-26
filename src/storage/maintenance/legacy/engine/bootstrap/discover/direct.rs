use crate::storage::maintenance::legacy::engine::{
    CleanupMemory, FixedControlError, MaintenanceTarget,
};

use crate::storage::inventory::default_direct;
use crate::storage::maintenance::lifecycle::ownership::prepare_automatic_direct;

pub(super) fn check(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Result<bool, FixedControlError> {
    let pair = default_direct(target);
    Ok(pair.database.is_file()
        && pair.manifest.is_file()
        && prepare_automatic_direct(&pair.database, &pair.manifest, memory)?.is_none())
}
