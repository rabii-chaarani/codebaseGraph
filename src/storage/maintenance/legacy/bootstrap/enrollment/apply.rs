use super::super::{LegacyEnrollmentAuthority, LegacySourceOwner, PreparedLegacyScope};
use super::{
    finish::enroll as finish,
    intake::{prepare, Request},
};
use crate::storage::locks::FixedControlError;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MutationGrant,
};

/// Enrollment keeps the reader-facing exclusions through the callback and
/// returns the separate janitor owner lease for association and payload work.
pub(in crate::storage::maintenance::legacy::bootstrap) fn enroll<R>(
    prepared: &mut PreparedLegacyScope,
    request: Request<'_, '_, '_>,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
    apply: &mut impl FnMut(
        &LegacyEnrollmentAuthority<'_>,
        &mut MutationGrant,
    ) -> Result<R, FixedControlError>,
) -> Result<(R, LegacySourceOwner), FixedControlError> {
    let confirmation = request.confirmation;
    let ready = prepare(prepared, request, grant, memory)?;
    finish(prepared, ready, confirmation, grant, apply)
}
