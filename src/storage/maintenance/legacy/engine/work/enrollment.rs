use crate::storage::maintenance::legacy::engine::{
    invalid, source, CleanupMemory, FixedControlError, FixedControlProblem,
    LegacyQuiescenceConfirmation, LegacySourceOwner, MutationGrant, PreparedLegacyScope,
};

use source::LegacyEnrollmentAuthority;

pub(super) fn apply<R>(
    scope: &mut PreparedLegacyScope,
    needs_confirmation: bool,
    confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
    apply: &mut impl FnMut(
        &LegacyEnrollmentAuthority<'_>,
        &mut MutationGrant,
    ) -> Result<R, FixedControlError>,
) -> Result<Option<(R, LegacySourceOwner)>, FixedControlError> {
    if needs_confirmation && confirmation.is_none() {
        return Err(invalid());
    }
    match source::with_legacy_enrollment(
        scope,
        source::enrollment_request::confirmed(confirmation),
        grant,
        memory,
        apply,
    ) {
        Ok(outcome) => Ok(Some(outcome)),
        Err(FixedControlError::Invalid(FixedControlProblem::Busy))
            if scope.enrollment_pending() =>
        {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}
