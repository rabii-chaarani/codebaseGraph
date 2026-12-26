use super::super::super::super::{record::read::validate_slot, slots::Images};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::lifecycle::controls::IntentFact;

pub(super) fn validate(
    images: &Images,
    intent: IntentFact,
    nonce: &[u8; 32],
) -> Result<(), FixedControlError> {
    validate_slot(
        images.intended_slot(),
        nonce,
        intent.after,
        Some(intent.slot_digest),
    )
}
