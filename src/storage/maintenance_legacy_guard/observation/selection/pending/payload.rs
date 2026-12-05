use super::super::super::super::super::locks::FixedControlError;
use super::super::super::super::super::maintenance_controls::IntentFact;
use super::super::super::super::{record::read::validate_slot, slots::Images};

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
