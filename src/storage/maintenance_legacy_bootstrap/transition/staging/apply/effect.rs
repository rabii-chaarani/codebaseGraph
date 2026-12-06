use super::{FixedControlError, LegacySourceOwner, PreparedLegacyStagingScope};
use crate::storage::maintenance_budget::{CleanupMemory, MutationGrant};
use crate::storage::maintenance_controls::CommitFact;
use crate::storage::maintenance_legacy_bootstrap::with_closed_staging_source;
use crate::storage::maintenance_legacy_guard::{PreparedSourcePublication, Record, STAGING_STATE};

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
