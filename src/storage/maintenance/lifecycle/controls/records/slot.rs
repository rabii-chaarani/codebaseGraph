use super::super::{
    finish, number, ControlFailure, SlotFact, PAYLOAD_BYTES, SLOT_BYTES, SLOT_MAGIC,
};
use super::validate::validate;

/// Preparation only: caller owns/reserves both source and destination bytes.
pub(crate) fn encode_slot(
    bytes: &mut [u8],
    incarnation: &[u8; 32],
    generation: u64,
    payload: &[u8],
) -> Result<SlotFact, ControlFailure> {
    if bytes.len() != SLOT_BYTES || payload.len() > PAYLOAD_BYTES {
        return Err(ControlFailure::Size);
    }
    bytes.fill(0);
    bytes[..8].copy_from_slice(SLOT_MAGIC);
    bytes[8..40].copy_from_slice(incarnation);
    bytes[40..48].copy_from_slice(&generation.to_le_bytes());
    bytes[48..56].copy_from_slice(&(payload.len() as u64).to_le_bytes());
    bytes[56..56 + payload.len()].copy_from_slice(payload);
    finish(bytes);
    decode_slot(bytes, incarnation)
}
pub(crate) fn decode_slot(
    bytes: &[u8],
    incarnation: &[u8; 32],
) -> Result<SlotFact, ControlFailure> {
    let bytes = validate(bytes, SLOT_BYTES, SLOT_MAGIC, incarnation)?;
    let payload_len = usize::try_from(number(&bytes[48..56])).map_err(|_| ControlFailure::Size)?;
    if payload_len > PAYLOAD_BYTES
        || bytes[56 + payload_len..SLOT_BYTES - 32]
            .iter()
            .any(|b| *b != 0)
    {
        return Err(ControlFailure::Size);
    }
    Ok(SlotFact {
        generation: number(&bytes[40..48]),
        payload_len,
        digest: bytes[SLOT_BYTES - 32..].try_into().unwrap(),
    })
}
