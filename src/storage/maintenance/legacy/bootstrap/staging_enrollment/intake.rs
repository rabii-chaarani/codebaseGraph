pub(super) mod admission;
pub(super) mod custody;

use super::{AcceptedLegacyRootCohort, PreparedLegacyStagingScope};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::scheduler::LegacyQuiescenceConfirmation;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MutationGrant,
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
