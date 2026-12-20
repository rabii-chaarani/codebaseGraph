mod authority;
mod entrypoints;
mod finish;
mod intake;

use super::{AcceptedLegacyRootCohort, LegacySourceOwner, PreparedLegacyStagingScope};
use crate::storage::{
    locks::FixedControlError,
    maintenance::collection::{
        budget::{CleanupMemory, MutationGrant},
        scheduler::LegacyQuiescenceConfirmation,
    },
};

type Apply<'a, R> = dyn FnMut(&LegacyStagingEnrollmentAuthority<'_>, &mut MutationGrant) -> Result<R, FixedControlError>
    + 'a;
pub(super) fn enroll<R>(
    prepared: &mut PreparedLegacyStagingScope,
    confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
    cohort: Option<&AcceptedLegacyRootCohort>,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
    apply: &mut Apply<'_, R>,
) -> Result<(R, LegacySourceOwner), FixedControlError> {
    let ready = intake::prepare(prepared, confirmation, cohort, grant, memory)?;
    let enrolled = finish::prepare(prepared, ready, grant)?;
    let result = apply(&enrolled.authority(), grant)?;
    Ok((result, enrolled.owner))
}

pub(crate) use authority::LegacyStagingEnrollmentAuthority;

#[cfg(test)]
pub(crate) use entrypoints::with_legacy_staging_enrollment;
pub(crate) use entrypoints::with_legacy_staging_enrollment_in_cohort;
