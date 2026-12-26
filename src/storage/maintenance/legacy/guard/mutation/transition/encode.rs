use super::super::SourceTransition;
use crate::storage::{
    locks::{FixedControlError, FixedControlProblem},
    maintenance::lifecycle::controls::{
        encode_intent, encode_slot, CommitFact, INTENT_BYTES, SLOT_BYTES,
    },
};

pub(in crate::storage::maintenance::legacy::guard) fn plan(
    update: &SourceTransition,
    slot: &mut [u8; SLOT_BYTES],
    intent: &mut [u8; INTENT_BYTES],
) -> Result<CommitFact, FixedControlError> {
    let nonce = &update.binding.nonce;
    let before = update.before;
    let after = &update.after;
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    if before.generation.checked_add(1) != Some(after.version) {
        return Err(invalid());
    }
    let fact = encode_slot(slot, nonce, after.version, &after.encode()).map_err(|_| invalid())?;
    encode_intent(intent, nonce, before, slot).map_err(|_| invalid())?;
    Ok(CommitFact {
        generation: after.version,
        active: 1 - before.active,
        slot_digest: fact.digest,
    })
}
