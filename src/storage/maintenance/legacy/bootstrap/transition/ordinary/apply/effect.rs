use super::{FixedControlError, LegacySourceOwner, PreparedLegacyScope};
use crate::storage::maintenance::{
    collection::budget::{CleanupMemory, MutationGrant},
    legacy::{
        bootstrap::with_closed_source,
        guard::{PreparedSourcePublication, Record, STATE},
    },
    lifecycle::controls::CommitFact,
};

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
