use crate::storage::maintenance::legacy::engine::{
    Action, CleanupMemory, EnrollmentWork, LegacyPreparationState, MaintenanceTarget, Preparation,
    PreparedTargetBinding,
};

use super::super::work;

mod observed;
mod paths;

/// Bind request-time source pins before opening the association job.
#[inline(never)]
pub(super) fn prepare(
    target: &MaintenanceTarget,
    binding: &PreparedTargetBinding,
    state: &mut LegacyPreparationState,
    memory: &CleanupMemory,
) -> Preparation {
    let Some(scope) = observed::prepare(target, binding, state, memory)? else {
        return Ok(None);
    };
    if !state.interest {
        return Ok(None);
    }
    work::pending(
        Action::Enrollment(EnrollmentWork {
            scope,
            owner: None,
            needs_confirmation: true,
        }),
        memory,
    )
    .map(Some)
}
