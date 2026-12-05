mod finish;
mod intake;

use super::{
    AcceptedLegacyRootCohort, LegacySourceOwner, LegacyStagingEnrollmentAuthority,
    PreparedLegacyStagingScope,
};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::{CleanupMemory, MutationGrant};
use crate::storage::maintenance_scheduler::LegacyQuiescenceConfirmation;

pub(super) fn enroll<R>(
    prepared: &mut PreparedLegacyStagingScope,
    confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
    cohort: Option<&AcceptedLegacyRootCohort>,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
    apply: &mut impl FnMut(
        &LegacyStagingEnrollmentAuthority<'_>,
        &mut MutationGrant,
    ) -> Result<R, FixedControlError>,
) -> Result<(R, LegacySourceOwner), FixedControlError> {
    let ready = intake::prepare(prepared, confirmation, cohort, grant, memory)?;
    let enrolled = finish::prepare(prepared, ready, grant)?;
    let result = apply(&enrolled.authority(), grant)?;
    Ok((result, enrolled.owner))
}
