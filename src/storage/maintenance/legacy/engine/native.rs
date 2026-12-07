use crate::storage::maintenance::legacy::engine::{
    CleanupMemory, LegacyPreparationState, MaintenanceTarget, Preparation, PreparedTargetBinding,
    ReferenceDomain, ReferenceEpoch,
};

use crate::storage::maintenance::legacy::generations_engine::LegacyNativeScope;

mod source;

#[allow(clippy::too_many_arguments)]
#[inline(never)]
pub(crate) fn prepare_native_work(
    target: &MaintenanceTarget,
    binding: &PreparedTargetBinding,
    domain: &ReferenceDomain,
    expected: &ReferenceEpoch,
    state: &mut LegacyPreparationState,
    mode: LegacyNativeScope,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Preparation {
    let source = source::Inputs {
        target,
        binding,
        domain,
        expected,
    };
    source::prepare(source, state, mode, memory, cancel)
}
