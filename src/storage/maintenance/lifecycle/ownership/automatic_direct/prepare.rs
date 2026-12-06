mod prepared;

use std::path::Path;

use super::{cohort, epoch, PreparedAutomaticDirect};
use {
    crate::storage::locks::FixedControlError, crate::storage::locks::RootedDirectory,
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};

/// Observe a verified factory-born epoch and its physical artifact root.
pub(crate) fn prepare_automatic_direct(
    database: &Path,
    manifest: &Path,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<PreparedAutomaticDirect>>, FixedControlError> {
    let floor = memory
        .reserve(std::mem::size_of::<PreparedAutomaticDirect>() + 16384)
        .map_err(FixedControlError::Resource)?;
    let Some((domain, epoch)) = epoch::covered_epoch(database, manifest)? else {
        return Ok(None);
    };
    let root = RootedDirectory::open_readonly_root(domain.artifact_root(), epoch.record.root)?;
    let Some(cohort_stamp) = cohort::capture(&root, &epoch.record)? else {
        return Ok(None);
    };
    let image = epoch::capture(&root, &epoch)?;
    prepared::allocate(epoch, image, cohort_stamp, floor, memory).map(Some)
}
