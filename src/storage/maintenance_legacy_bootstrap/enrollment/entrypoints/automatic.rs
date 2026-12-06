use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::{CleanupMemory, MutationGrant};
use crate::storage::maintenance_legacy_bootstrap::{
    enrollment::{apply::enroll, intake::Request},
    LegacyEnrollmentAuthority, LegacySourceOwner, PreparedLegacyScope,
};
use crate::storage::maintenance_ownership::PreparedAutomaticDirect;

/// A separate upgraded-protocol lane. No user permission or root cohort is
/// fabricated: the actual guarded-creation E capability is verified under the
/// same real writer/native/root guards before any source-state publication.
pub(crate) fn with_legacy_enrollment_automatic<R>(
    prepared: &mut PreparedLegacyScope,
    automatic: &mut PreparedAutomaticDirect,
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
            cohort: None,
            automatic: Some(automatic),
        },
        grant,
        memory,
        apply,
    )
}
