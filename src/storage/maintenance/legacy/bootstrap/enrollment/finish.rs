mod boundary;
mod callback;
mod owner;

use super::intake::Ready;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::collection::scheduler::LegacyQuiescenceConfirmation;
use {
    crate::storage::maintenance::legacy::bootstrap::LegacyEnrollmentAuthority,
    crate::storage::maintenance::legacy::bootstrap::LegacySourceOwner,
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope,
};

pub(super) fn enroll<R>(
    prepared: &mut PreparedLegacyScope,
    ready: Ready<'_>,
    confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
    grant: &mut MutationGrant,
    apply: &mut impl FnMut(
        &LegacyEnrollmentAuthority<'_>,
        &mut MutationGrant,
    ) -> Result<R, FixedControlError>,
) -> Result<(R, LegacySourceOwner), FixedControlError> {
    let (boundary, incarnation) = boundary::open(prepared, ready, grant)?;
    let result = callback::apply(
        prepared,
        &boundary,
        (incarnation, confirmation),
        grant,
        apply,
    )?;
    let owner = owner::retain(prepared, boundary)?;
    Ok((result, owner))
}
