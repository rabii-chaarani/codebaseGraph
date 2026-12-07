use crate::storage::maintenance::legacy::engine::{
    CleanupMemory, LegacyPreparationState, MaintenanceTarget, Preparation, PreparedTargetBinding,
};

use super::{default, discover, managed};
use crate::storage::maintenance::legacy::generations_engine::prepare_root_cohort_boxed;

/// Runs before observing E: original stores may have no E/cohort controls yet.
/// Initial confirmation is consumed solely by this actual administrative role.
#[allow(clippy::too_many_arguments)]
pub(crate) fn prepare_bootstrap_work(
    target: &MaintenanceTarget,
    binding: &PreparedTargetBinding,
    state: &mut LegacyPreparationState,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
    legacy_interest: bool,
) -> Preparation {
    if cancel() {
        return Ok(None);
    }
    state.interest |= legacy_interest;
    state.operator_required = discover::operator_interest(target, memory, cancel)?;
    if prepare_root_cohort_boxed(target, binding, memory)?.is_some() {
        state.operator_required = false;
        if let Some(work) = default::prepare(target, binding, state, memory)? {
            return Ok(Some(work));
        }
        if !state.interest {
            return Ok(None);
        }
    }
    managed::prepare(target, binding, state, memory)
}
