mod authorize;
mod boundary;
mod directories;
mod payload;

use super::super::{LegacyEnrollmentAuthority, LegacySourceOwner, PreparedLegacyScope};
use crate::storage::locks::FixedControlError;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MutationGrant,
};

/// Reacquires the reader-facing exclusions for the duration of the effect.
pub(crate) fn with_closed_source<R>(
    prepared: &mut PreparedLegacyScope,
    owner: &LegacySourceOwner,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
    apply: &mut impl FnMut(
        &LegacyEnrollmentAuthority<'_>,
        &mut MutationGrant,
    ) -> Result<R, FixedControlError>,
) -> Result<R, FixedControlError> {
    grant.check()?;
    let _floor = memory.reserve(24576).map_err(FixedControlError::Resource)?;
    authorize::current(prepared, owner, memory)?;
    let directories = directories::open(prepared, grant)?;
    let guards = boundary::lock(prepared, owner, &directories, grant)?;
    payload::require_current(prepared, owner, grant)?;
    let result = apply(
        &guards.authority(&directories, prepared.location.kind, owner),
        grant,
    )?;
    grant.check()?;
    Ok(result)
}
