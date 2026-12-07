use super::super::super::super::{record::read::validate_slot, slots::Images};
use super::super::super::{durable, transition};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;
use std::fs::File;
use {
    crate::storage::maintenance::lifecycle::controls::CommitFact,
    crate::storage::maintenance::lifecycle::controls::IntentFact,
};

pub(super) fn finish(
    state: &File,
    images: &Images,
    nonce: [u8; 32],
    intent: IntentFact,
    rewrite: bool,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    let slot = images.intended_slot();
    validate_slot(slot, &nonce, intent.after, None)?;
    if rewrite {
        durable::write_slot(state, intent.target, slot, grant)?;
    }
    let commit = CommitFact {
        generation: intent.after,
        active: intent.target,
        slot_digest: intent.slot_digest,
    };
    transition::write_commit(state, &nonce, commit, grant)
}
