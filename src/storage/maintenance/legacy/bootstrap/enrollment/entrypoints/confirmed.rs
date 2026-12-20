use crate::storage::{
    locks::FixedControlError,
    maintenance::{
        collection::{
            budget::{CleanupMemory, MutationGrant},
            scheduler::LegacyQuiescenceConfirmation,
        },
        legacy::bootstrap::{
            enrollment::{apply::enroll, intake::Request},
            AcceptedLegacyRootCohort, LegacyEnrollmentAuthority, LegacySourceOwner,
            PreparedLegacyScope,
        },
    },
};

pub(crate) fn with_legacy_enrollment<R>(
    prepared: &mut PreparedLegacyScope,
    confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
    apply: &mut impl FnMut(
        &LegacyEnrollmentAuthority<'_>,
        &mut MutationGrant,
    ) -> Result<R, FixedControlError>,
) -> Result<(R, LegacySourceOwner), FixedControlError> {
    enroll(
        prepared,
        Request {
            confirmation,
            cohort: None,
            automatic: None,
        },
        grant,
        memory,
        apply,
    )
}

pub(crate) fn with_legacy_enrollment_in_cohort<R>(
    prepared: &mut PreparedLegacyScope,
    cohort: &AcceptedLegacyRootCohort,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
    apply: &mut impl FnMut(
        &LegacyEnrollmentAuthority<'_>,
        &mut MutationGrant,
    ) -> Result<R, FixedControlError>,
) -> Result<(R, LegacySourceOwner), FixedControlError> {
    enroll(
        prepared,
        Request {
            confirmation: None,
            cohort: Some(cohort),
            automatic: None,
        },
        grant,
        memory,
        apply,
    )
}
