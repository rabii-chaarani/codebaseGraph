use super::super::super::{finish, CommitFact};
use super::{
    decode_intent, decode_slot, ControlFailure, IntentFact, INTENT_BYTES, INTENT_MAGIC, SLOT_BYTES,
};

pub(crate) fn encode_intent(
    bytes: &mut [u8],
    incarnation: &[u8; 32],
    current: CommitFact,
    next_slot: &[u8],
) -> Result<IntentFact, ControlFailure> {
    if bytes.len() != INTENT_BYTES || current.active > 1 {
        return Err(ControlFailure::Size);
    }
    let next = decode_slot(next_slot, incarnation)?;
    if current.generation.checked_add(1) != Some(next.generation) {
        return Err(ControlFailure::Sequence);
    }
    bytes.fill(0);
    bytes[..8].copy_from_slice(INTENT_MAGIC);
    bytes[8..40].copy_from_slice(incarnation);
    bytes[40..48].copy_from_slice(&current.generation.to_le_bytes());
    bytes[48..56].copy_from_slice(&next.generation.to_le_bytes());
    bytes[56..64].copy_from_slice(&((1 - current.active) as u64).to_le_bytes());
    bytes[64..96].copy_from_slice(&next.digest);
    bytes[96..96 + SLOT_BYTES].copy_from_slice(next_slot);
    finish(bytes);
    decode_intent(bytes, incarnation)
}
