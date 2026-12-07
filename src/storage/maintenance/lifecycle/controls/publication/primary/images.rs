use super::super::super::{encode_commit, encode_intent, encode_slot, invalid_control_io};
use super::{CommitFact, PrimaryPublicationScratch};

pub(super) fn prepare(
    current: CommitFact,
    incarnation: &[u8; 32],
    payload: &[u8],
    scratch: &mut PrimaryPublicationScratch,
) -> std::io::Result<CommitFact> {
    let generation = current
        .generation
        .checked_add(1)
        .ok_or_else(invalid_control_io)?;
    let slot = encode_slot(&mut scratch.slot, incarnation, generation, payload)
        .map_err(|_| invalid_control_io())?;
    let intent = encode_intent(&mut scratch.intent, incarnation, current, &scratch.slot)
        .map_err(|_| invalid_control_io())?;
    let next = CommitFact {
        generation,
        active: intent.target,
        slot_digest: slot.digest,
    };
    encode_commit(&mut scratch.commit, incarnation, next).map_err(|_| invalid_control_io())?;
    Ok(next)
}
