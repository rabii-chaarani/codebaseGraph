use super::{enroll, LegacyStagingEnrollmentAuthority};
use crate::storage::locks::FixedControlError;
#[cfg(test)]
use crate::storage::maintenance::collection::scheduler::LegacyQuiescenceConfirmation;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MutationGrant,
};
use {
    crate::storage::maintenance::legacy::bootstrap::AcceptedLegacyRootCohort,
    crate::storage::maintenance::legacy::bootstrap::LegacySourceOwner,
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyStagingScope,
};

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
