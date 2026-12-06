use super::{enroll, LegacyStagingEnrollmentAuthority};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::{CleanupMemory, MutationGrant};
use crate::storage::maintenance_legacy_bootstrap::{
    AcceptedLegacyRootCohort, LegacySourceOwner, PreparedLegacyStagingScope,
};
#[cfg(test)]
use crate::storage::maintenance_scheduler::LegacyQuiescenceConfirmation;

#[cfg(test)]
pub(crate) fn with_legacy_staging_enrollment<R>(
    prepared: &mut PreparedLegacyStagingScope,
    confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
    apply: &mut impl FnMut(
        &LegacyStagingEnrollmentAuthority<'_>,
        &mut MutationGrant,
    ) -> Result<R, FixedControlError>,
) -> Result<(R, LegacySourceOwner), FixedControlError> {
    enroll(prepared, confirmation, None, grant, memory, apply)
}

pub(crate) fn with_legacy_staging_enrollment_in_cohort<R>(
    prepared: &mut PreparedLegacyStagingScope,
    cohort: &AcceptedLegacyRootCohort,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
    apply: &mut impl FnMut(
        &LegacyStagingEnrollmentAuthority<'_>,
        &mut MutationGrant,
    ) -> Result<R, FixedControlError>,
) -> Result<(R, LegacySourceOwner), FixedControlError> {
    enroll(prepared, None, Some(cohort), grant, memory, apply)
}
