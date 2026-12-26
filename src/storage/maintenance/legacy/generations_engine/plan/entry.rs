use crate::storage::inventory::MaintenanceTarget;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::generations_engine::{
    work::WorkResult, LegacyNativePreparationState, LegacyNativeScope,
};
use crate::storage::maintenance::lifecycle::admission::PreparedTargetBinding;
use crate::storage::maintenance::lifecycle::ownership::{ReferenceDomain, ReferenceEpoch};

mod select;

struct Request<'a> {
    target: &'a MaintenanceTarget,
    binding: &'a PreparedTargetBinding,
    domain: &'a ReferenceDomain,
    expected: &'a ReferenceEpoch,
    mode: LegacyNativeScope,
    memory: &'a CleanupMemory,
    cancel: &'a dyn Fn() -> bool,
}

/// Preparation and all retained payload disposal run on the joined worker,
/// outside the execution permit. Each returned work owns at most one payload
/// validation, or the association job's actual native pair.
#[allow(clippy::too_many_arguments)]
#[inline(never)]
pub(crate) fn prepare_work(
    target: &MaintenanceTarget,
    binding: &PreparedTargetBinding,
    domain: &ReferenceDomain,
    expected: &ReferenceEpoch,
    mode: LegacyNativeScope,
    state: &mut LegacyNativePreparationState,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> WorkResult {
    select::prepare(
        Request {
            target,
            binding,
            domain,
            expected,
            mode,
            memory,
            cancel,
        },
        state,
    )
}
