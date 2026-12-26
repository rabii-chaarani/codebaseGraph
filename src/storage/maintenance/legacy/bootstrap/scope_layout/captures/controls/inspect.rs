use super::{confirmation::caches, selector::capture, Controls};
use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::{FixedControlError, FixedControlScratch};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::bootstrap::cohort_scope::digest;
use {
    crate::storage::maintenance::legacy::bootstrap::scope_layout::location::Location,
    crate::storage::maintenance::legacy::bootstrap::scope_layout::runs::inspect_managed_runs,
};

pub(in crate::storage::maintenance::legacy::bootstrap::scope_layout::captures) fn read(
    target: &MaintenanceTarget,
    location: &Location,
    scratch: &mut FixedControlScratch,
    memory: &CleanupMemory,
) -> Result<Controls, FixedControlError> {
    let confirmation_caches = caches(target, scratch)?;
    let cohort_scope = digest(target, &location.root, &location.artifact, memory)?;
    let administration_selector = capture(location, scratch)?;
    let enrollment_runs = inspect_managed_runs(location.kind, &location.root, memory)?;
    Ok(Controls {
        confirmation_caches,
        cohort_scope,
        administration_selector,
        enrollment_runs,
    })
}
