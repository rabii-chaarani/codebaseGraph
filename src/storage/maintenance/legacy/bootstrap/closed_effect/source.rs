mod authorize;
mod boundary;
mod directories;
mod payload;

use super::super::{LegacyEnrollmentAuthority, LegacySourceOwner, PreparedLegacyScope};
use crate::storage::{
    locks::FixedControlError,
    maintenance::collection::budget::{CleanupMemory, MutationGrant},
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
    let _floor = authorize::current(prepared, owner, memory, grant)?;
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
