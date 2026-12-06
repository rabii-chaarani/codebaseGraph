use super::super::{number, ControlFailure, IntentFact, INTENT_BYTES, INTENT_MAGIC, SLOT_BYTES};
use super::slot::decode_slot;
use super::validate::validate;

mod encode;

pub(crate) use encode::encode_intent;

pub(crate) fn decode_intent(
    bytes: &[u8],
    incarnation: &[u8; 32],
) -> Result<IntentFact, ControlFailure> {
    let bytes = validate(bytes, INTENT_BYTES, INTENT_MAGIC, incarnation)?;
    let before = number(&bytes[40..48]);
    let after = number(&bytes[48..56]);
    let target = usize::try_from(number(&bytes[56..64])).map_err(|_| ControlFailure::Size)?;
    let slot = decode_slot(&bytes[96..96 + SLOT_BYTES], incarnation)?;
    if before.checked_add(1) != Some(after)
        || slot.generation != after
        || target > 1
        || slot.digest.as_slice() != &bytes[64..96]
    {
        return Err(ControlFailure::Sequence);
    }
    Ok(IntentFact {
        before,
        after,
        target,
        slot_digest: slot.digest,
    })
}
