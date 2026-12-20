pub(super) mod admission;
pub(super) mod custody;

use super::{AcceptedLegacyRootCohort, PreparedLegacyStagingScope};
use crate::storage::{
    locks::FixedControlError,
    maintenance::collection::{
        budget::{CleanupMemory, MutationGrant},
        scheduler::LegacyQuiescenceConfirmation,
    },
};

pub(super) struct Ready {
    pub(super) permission: admission::Permission,
    pub(super) custody: custody::Custody,
}

pub(super) fn prepare(
    prepared: &mut PreparedLegacyStagingScope,
    confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
    cohort: Option<&AcceptedLegacyRootCohort>,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<Ready, FixedControlError> {
    let permission = admission::accept(prepared, confirmation, cohort, grant, memory)?;
    let custody = custody::acquire(prepared, &permission, grant, memory)?;
    Ok(Ready {
        permission,
        custody,
    })
}
