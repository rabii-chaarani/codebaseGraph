use super::{FixedControlError, LegacySourceOwner, PreparedLegacyStagingScope};
use crate::storage::maintenance::legacy::bootstrap::with_closed_staging_source;
use crate::storage::maintenance::lifecycle::controls::CommitFact;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MutationGrant,
};
use {
    crate::storage::maintenance::legacy::guard::PreparedSourcePublication,
    crate::storage::maintenance::legacy::guard::Record,
    crate::storage::maintenance::legacy::guard::STAGING_STATE,
};

pub(super) fn publish(
    prepared: &mut PreparedLegacyStagingScope,
    owner: &LegacySourceOwner,
    publication: &PreparedSourcePublication,
    updated: Record,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<CommitFact, FixedControlError> {
    with_closed_staging_source(prepared, owner, grant, memory, &mut |authority, grant| {
        let state = authority.root.open_existing(STAGING_STATE)?;
        publication.publish(&state, owner.binding, owner.commit, updated, grant)
    })
}
