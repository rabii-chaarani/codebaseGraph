use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance::legacy::bootstrap::{
    observe_accepted_root_cohort_boxed, AcceptedLegacyRootCohort,
};
use crate::storage::maintenance::lifecycle::admission::PreparedTargetBinding;

mod presence;

pub(in super::super) use presence::root_cohort_control_exists;

#[inline(never)]
pub(crate) fn prepare_root_cohort_boxed(
    target: &MaintenanceTarget,
    binding: &PreparedTargetBinding,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<AcceptedLegacyRootCohort>>, FixedControlError> {
    observe_accepted_root_cohort_boxed(target, binding, memory)
}
