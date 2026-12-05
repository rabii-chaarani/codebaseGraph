use super::super::super::super::super::locks::{
    read_fixed_range, FixedControlError, FixedControlProblem,
};
use super::super::super::super::super::maintenance_controls::{
    decode_intent, IntentFact, INTENT_BYTES, SLOT_BYTES,
};
use super::super::super::super::disk::intent_offset;
use std::fs::File;

pub(super) fn read(
    state: &File,
    nonce: &[u8; 32],
) -> Result<(IntentFact, [u8; SLOT_BYTES]), FixedControlError> {
    let mut wire = [0; INTENT_BYTES];
    read_fixed_range(state, intent_offset(), &mut wire)?;
    let intent = decode_intent(&wire, nonce)
        .map_err(|_| FixedControlError::Invalid(FixedControlProblem::InvalidRecord))?;
    Ok((intent, wire[96..96 + SLOT_BYTES].try_into().unwrap()))
}
