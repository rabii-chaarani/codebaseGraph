mod prepared;

use super::{cohort, epoch, PreparedAutomaticDirect};
use crate::storage::{
    locks::{FixedControlError, RootedDirectory},
    maintenance_budget::{CleanupMemory, MemoryBox},
    maintenance_ownership::DirectLayout,
};

/// Observe a verified factory-born epoch and its physical artifact root.
pub(crate) fn prepare_automatic_direct(
    layout: &DirectLayout,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<PreparedAutomaticDirect>>, FixedControlError> {
    let floor = memory
        .reserve(std::mem::size_of::<PreparedAutomaticDirect>() + 16384)
        .map_err(FixedControlError::Resource)?;
    let Some((domain, epoch)) = epoch::covered_epoch(layout)? else {
        return Ok(None);
    };
    let root = RootedDirectory::open_readonly_root(domain.artifact_root(), epoch.record.root)?;
    let Some(cohort_stamp) = cohort::capture(&root, &epoch.record)? else {
        return Ok(None);
    };
    let image = epoch::capture(&root, &epoch)?;
    prepared::allocate(epoch, image, cohort_stamp, floor, memory).map(Some)
}
