mod build;
mod coverage;
mod root;

use super::AcceptedLegacyRootCohort;
use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::lifecycle::admission::PreparedTargetBinding;
use std::cell::RefCell;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};

/// Captures the administrative enrollment proof in charged storage for the worker.
#[inline(never)]
pub(crate) fn observe_accepted_root_cohort_boxed(
    target: &MaintenanceTarget,
    binding: &PreparedTargetBinding,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<AcceptedLegacyRootCohort>>, FixedControlError> {
    let floor = memory
        .reserve(
            std::mem::size_of::<AcceptedLegacyRootCohort>()
                + 65536
                + target.repository_root.as_os_str().as_encoded_bytes().len() * 16,
        )
        .map_err(FixedControlError::Resource)?;
    let mut current = duplicate_binding(binding, memory)?;
    if !current.is_current()? {
        return Ok(None);
    }
    let Some(root) = root::observe(target, memory)? else {
        return Ok(None);
    };
    let Some(coverage) = coverage::observe(target, &root, memory)? else {
        return Ok(None);
    };
    build::boxed(root, coverage, binding, floor, memory).map(Some)
}

#[inline(never)]
fn duplicate_binding(
    binding: &PreparedTargetBinding,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedTargetBinding>, FixedControlError> {
    let binding = binding.duplicate(memory)?;
    MemoryBox::new(binding, memory).map_err(FixedControlError::Resource)
}

fn retained_binding(
    binding: &PreparedTargetBinding,
    memory: &CleanupMemory,
) -> Result<RefCell<MemoryBox<PreparedTargetBinding>>, FixedControlError> {
    duplicate_binding(binding, memory).map(RefCell::new)
}
