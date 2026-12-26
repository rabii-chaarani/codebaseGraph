use super::{BackupIssue, CleanupMemory, MaintenanceTarget};
use crate::storage::locks::FixedControlScratch;
use crate::storage::maintenance::collection::backup::MemoryReservation;

pub(super) fn paths(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Result<MemoryReservation, BackupIssue> {
    let path_bytes = crate::storage::inventory::data_path_bytes(target)
        .and_then(|n| n.checked_mul(8))
        .and_then(|n| n.checked_add(8192))
        .ok_or(BackupIssue::ResourceLimit)?;
    memory
        .reserve(path_bytes)
        .map_err(|_| BackupIssue::ResourceLimit)
}

pub(super) fn scratch(memory: &CleanupMemory) -> Result<FixedControlScratch, BackupIssue> {
    FixedControlScratch::new(
        memory
            .reserve(FixedControlScratch::required_bytes())
            .map_err(|_| BackupIssue::ResourceLimit)?,
    )
    .map_err(|_| BackupIssue::Unknown)
}
