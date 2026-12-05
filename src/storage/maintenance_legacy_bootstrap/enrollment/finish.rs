mod boundary;
mod callback;
mod owner;

use super::intake::Ready;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_legacy_bootstrap::{
    LegacyEnrollmentAuthority, LegacySourceOwner, PreparedLegacyScope,
};
use crate::storage::maintenance_scheduler::LegacyQuiescenceConfirmation;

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
