use super::{FixedControlError, LegacySourceOwner, PreparedLegacyScope};
use crate::storage::maintenance_budget::{CleanupMemory, MutationGrant};
use crate::storage::maintenance_controls::CommitFact;
use crate::storage::maintenance_legacy_bootstrap::with_closed_source;
use crate::storage::maintenance_legacy_guard::{PreparedSourcePublication, Record, STATE};

pub(super) fn publish(
    prepared: &mut PreparedLegacyScope,
    owner: &LegacySourceOwner,
    publication: &PreparedSourcePublication,
    updated: Record,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<CommitFact, FixedControlError> {
    with_closed_source(prepared, owner, grant, memory, &mut |authority, grant| {
        let state = authority.directory().open_existing(STATE)?;
        publication.publish(&state, owner.binding, owner.commit, updated, grant)
    })
}
