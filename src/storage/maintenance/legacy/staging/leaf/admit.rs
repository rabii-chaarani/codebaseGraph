mod bound;
mod reserve;

use super::{PreparedStagingLeaf, StagingLeafMutation};
use crate::storage::locks::FixedControlError as Error;
use crate::storage::maintenance::collection::budget::{CleanupMemory, MutationGrant};
use crate::storage::maintenance::legacy::bootstrap::{
    with_closed_staging_source, LegacySourceOwner, PreparedLegacyStagingScope,
};

impl PreparedStagingLeaf {
    pub(crate) fn with_admitted<R>(
        &self,
        scope: &mut PreparedLegacyStagingScope,
        owner: &LegacySourceOwner,
        grant: &mut MutationGrant,
        caller_callback_entries: usize,
        memory: &CleanupMemory,
        apply: &mut impl FnMut(&StagingLeafMutation<'_>, &mut MutationGrant) -> Result<R, Error>,
    ) -> Result<R, Error> {
        // Reserve the caller's complete effects before the independently charged source opens.
        reserve::effects(grant, caller_callback_entries)?;
        with_closed_staging_source(scope, owner, grant, memory, &mut |authority, grant| {
            self.with_verified_leaf(authority, grant, apply)
        })
    }
}
