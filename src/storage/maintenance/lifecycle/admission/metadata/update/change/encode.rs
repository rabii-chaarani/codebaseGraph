use super::super::super::super::{invalid, Problem};
use super::{image, AdmissionError, CommitFact};
use crate::storage::maintenance::lifecycle::controls as c;

pub(super) fn control(
    bytes: &mut [u8],
    incarnation: &[u8; 32],
    before: CommitFact,
    payload: &[u8],
) -> Result<CommitFact, AdmissionError> {
    let (slot, intent, commit) = image::fields(bytes);
    let generation = before
        .generation
        .checked_add(1)
        .ok_or_else(|| invalid(Problem::EpochExhausted))?;
    let fact = c::encode_slot(slot, incarnation, generation, payload)
        .map_err(|_| invalid(Problem::InvalidRecord))?;
    let intended = c::encode_intent(intent, incarnation, before, slot)
        .map_err(|_| invalid(Problem::InvalidRecord))?;
    let next = c::CommitFact {
        generation,
        active: intended.target,
        slot_digest: fact.digest,
    };
    c::encode_commit(commit, incarnation, next).map_err(|_| invalid(Problem::InvalidRecord))?;
    Ok(next)
}
