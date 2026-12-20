use crate::storage::inventory::MaintenanceTarget;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::lifecycle::admission::PreparedTargetBinding;
use {
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    crate::storage::maintenance::lifecycle::ownership::ReferenceEpoch,
};

use super::super::super::errors::changed;
use super::super::super::state::GenerationPreparationState;
use super::super::{context::Planner, result::WorkResult};
use super::resolve;

#[inline(never)]
pub(crate) fn prepare_work(
    target: &MaintenanceTarget,
    binding: &PreparedTargetBinding,
    domain: &ReferenceDomain,
    expected: &ReferenceEpoch,
    state: &mut GenerationPreparationState,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> WorkResult {
    state.observed = None;
    if cancel() {
        return Err(changed());
    }
    if binding.is_legacy() || target.direct_pair.is_some() {
        return Ok(None);
    }

    let Some((scope, metadata)) = resolve(target, domain, expected, memory)? else {
        return Ok(None);
    };
    Planner {
        target,
        domain,
        expected,
        memory,
        cancel,
    }
    .route_generation(state, metadata, scope)
}
