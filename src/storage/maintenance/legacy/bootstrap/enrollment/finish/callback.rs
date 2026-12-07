mod authority;
mod receipt;
mod recheck;

use super::{boundary::Boundary, LegacyEnrollmentAuthority, PreparedLegacyScope};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::collection::scheduler::LegacyQuiescenceConfirmation;

pub(super) fn apply<R>(
    prepared: &mut PreparedLegacyScope,
    boundary: &Boundary,
    source: ([u8; 32], Option<&LegacyQuiescenceConfirmation<'_>>),
    grant: &mut MutationGrant,
    apply: &mut impl FnMut(
        &LegacyEnrollmentAuthority<'_>,
        &mut MutationGrant,
    ) -> Result<R, FixedControlError>,
) -> Result<R, FixedControlError> {
    let authority = authority::borrow(prepared.location.kind, boundary, source);
    let result = apply(&authority, grant)?;
    recheck::verify(prepared, &boundary.accepted.record, grant)?;
    receipt::capture(prepared, boundary)?;
    Ok(result)
}
