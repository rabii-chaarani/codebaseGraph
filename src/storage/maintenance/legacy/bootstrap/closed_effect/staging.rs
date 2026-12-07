mod authorize;
mod enter;

use super::super::{
    LegacySourceOwner, LegacyStagingEnrollmentAuthority, PreparedLegacyStagingScope,
};
use crate::storage::locks::FixedControlError;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MutationGrant,
};

pub(crate) fn with_closed_staging_source<R>(
    prepared: &mut PreparedLegacyStagingScope,
    owner: &LegacySourceOwner,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
    apply: &mut impl FnMut(
        &LegacyStagingEnrollmentAuthority<'_>,
        &mut MutationGrant,
    ) -> Result<R, FixedControlError>,
) -> Result<R, FixedControlError> {
    grant.check()?;
    let _floor = memory.reserve(24576).map_err(FixedControlError::Resource)?;
    authorize::current(prepared, owner, memory)?;
    let custody = enter::open(prepared, owner, grant)?;
    apply(
        &LegacyStagingEnrollmentAuthority {
            root: &custody.root,
            staging: &custody.staging,
            _gate: &custody.gate,
            version: owner.closed_version(),
        },
        grant,
    )
}
