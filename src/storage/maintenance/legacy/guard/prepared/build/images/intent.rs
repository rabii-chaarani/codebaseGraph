use super::super::super::super::disk::intent_offset;
use std::fs::File;
use {
    crate::storage::locks::read_fixed_range, crate::storage::locks::FixedControlError,
    crate::storage::locks::FixedControlProblem,
};
use {
    crate::storage::maintenance::lifecycle::controls::decode_intent,
    crate::storage::maintenance::lifecycle::controls::IntentFact,
    crate::storage::maintenance::lifecycle::controls::INTENT_BYTES,
    crate::storage::maintenance::lifecycle::controls::SLOT_BYTES,
};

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
