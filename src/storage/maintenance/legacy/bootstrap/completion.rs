mod authority;
mod authorize;
mod enter;
pub(super) mod publish;

use authority::LegacyCompletionAuthority;

use super::{LegacySourceOwner, PreparedLegacyScope};
use crate::storage::locks::FixedControlError;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MutationGrant,
};

pub(crate) fn with_legacy_root_completion<R>(
    prepared: &mut PreparedLegacyScope,
    owner: &LegacySourceOwner,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
    apply: &mut impl FnMut(
        &LegacyCompletionAuthority<'_>,
        &mut MutationGrant,
    ) -> Result<R, FixedControlError>,
) -> Result<R, FixedControlError> {
    let _floor = memory.reserve(32768).map_err(FixedControlError::Resource)?;
    authorize::current(prepared, owner, memory)?;
    let custody = enter::open(prepared, owner, grant)?;
    apply(&LegacyCompletionAuthority { custody: &custody }, grant)
}
