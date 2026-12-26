use super::{durable, transition, SourceTransition};
use crate::storage::maintenance::lifecycle::controls::{CommitFact, INTENT_BYTES, SLOT_BYTES};
use crate::storage::{locks::FixedControlError, maintenance::collection::budget::MutationGrant};
use std::fs::File;

pub(in crate::storage) fn publish_record(
    state: &File,
    update: SourceTransition,
    grant: &mut MutationGrant,
) -> Result<CommitFact, FixedControlError> {
    let mut slot = [0; SLOT_BYTES];
    let mut intent = [0; INTENT_BYTES];
    let commit = transition::plan(&update, &mut slot, &mut intent)?;
    // Only fixed owned-control images are written during this admitted transition.
    durable::write_intent(state, &intent, grant)?;
    durable::write_slot(state, commit.active, &slot, grant)?;
    transition::write_commit(state, &update.binding.nonce, commit, grant)?;
    durable::clear_intent(state, grant)?;
    Ok(commit)
}
