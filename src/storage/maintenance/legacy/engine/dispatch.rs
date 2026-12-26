mod request;
mod run;

use super::{
    CleanupMemory, LegacyPreparationState, MaintenanceTarget, Preparation, PreparedTargetBinding,
    ReferenceDomain, ReferenceEpoch,
};

pub(in crate::storage::maintenance::legacy::engine) use request::Request;

/// Prepare the accepted root cohort before reading the current shared slot.
#[allow(clippy::too_many_arguments)]
pub(crate) fn prepare_work(
    target: &MaintenanceTarget,
    binding: &PreparedTargetBinding,
    domain: &ReferenceDomain,
    expected: &ReferenceEpoch,
    state: &mut LegacyPreparationState,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Preparation {
    Request {
        target,
        binding,
        domain,
        expected,
        memory,
        cancel,
    }
    .dispatch(state)
}
