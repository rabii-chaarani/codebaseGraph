use crate::storage::maintenance::legacy::engine::{
    CleanupMemory, LegacyPreparationState, MaintenanceTarget, Preparation, PreparedTargetBinding,
};

use super::active::active_generation;

mod complete;
mod coverage;
mod observed;

pub(super) fn prepare(
    target: &MaintenanceTarget,
    binding: &PreparedTargetBinding,
    state: &mut LegacyPreparationState,
    memory: &CleanupMemory,
) -> Preparation {
    let Some((storage, generation)) = active_generation(target, memory)? else {
        return Ok(None);
    };
    let Some((scope, accepted)) =
        observed::prepare(target, binding, state, (&storage, &generation), memory)?
    else {
        return Ok(None);
    };
    complete::prepare(&storage, scope, state.interest || !accepted, memory)
}
