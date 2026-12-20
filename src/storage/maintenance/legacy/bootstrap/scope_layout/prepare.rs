use super::super::{LegacyScope, PreparedLegacyScope};
use super::{assemble::boxed, captures::read, plan::build};
use crate::storage::{
    inventory::MaintenanceTarget,
    locks::FixedControlError,
    maintenance::{
        collection::budget::{CleanupMemory, MemoryBox},
        lifecycle::admission::PreparedTargetBinding,
    },
};

// Layout construction and source observation use distinct stack frames.
// The returned charged allocation owns every field before source observation.
#[inline(never)]
pub(in crate::storage::maintenance::legacy::bootstrap) fn prepare(
    target: &MaintenanceTarget,
    binding: &PreparedTargetBinding,
    scope: LegacyScope<'_>,
    freeze_cache: bool,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedLegacyScope>, FixedControlError> {
    let plan = build(target, scope, memory)?;
    let captures = read(target, &plan, memory)?;
    boxed(binding, plan, captures, freeze_cache, memory)
}
