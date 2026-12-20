mod authorize;
mod enter;

use super::super::{
    LegacySourceOwner, LegacyStagingEnrollmentAuthority, PreparedLegacyStagingScope,
};
use crate::storage::{
    locks::FixedControlError,
    maintenance::collection::budget::{CleanupMemory, MutationGrant},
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
    let _floor = authorize::current(prepared, owner, memory, grant)?;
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
