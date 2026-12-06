use super::{BackupIssue, CleanupMemory, MaintenanceTarget};
use crate::storage::locks::FixedControlScratch;
use crate::storage::maintenance::collection::backup::MemoryReservation;

pub(super) fn paths(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Result<MemoryReservation, BackupIssue> {
    let path_bytes = target
        .repository_root
        .as_os_str()
        .len()
        .checked_add(target.state_root.as_os_str().len())
        .and_then(|n| {
            n.checked_add(
                target
                    .storage_root
                    .as_ref()
                    .map_or(0, |p| p.as_os_str().len()),
            )
        })
        .and_then(|n| {
            n.checked_add(target.direct_pair.as_ref().map_or(0, |p| {
                p.database.as_os_str().len() + p.manifest.as_os_str().len()
            }))
        })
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
