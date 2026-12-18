use super::super::super::{codec::decode, history::ReceiptBinding, OriginFacts, OriginObservation};
use crate::error::NativeError;
use crate::storage::locks::file_identity;
use std::fs::File;

pub(super) fn observe(
    frames: &[[u8; super::FRAME]],
    binding: &ReceiptBinding,
    payload: &File,
) -> Result<OriginObservation, NativeError> {
    let mut previous: Option<OriginFacts> = None;
    for (index, image) in frames.iter().enumerate() {
        let Some(facts) = decode(image) else {
            return Ok(OriginObservation::Unknown("origin_frame_invalid"));
        };
        if !binding.matches_frame(index, &facts)
            || facts.payload != file_identity(payload)?
            || facts.receipt != binding.receipt
        {
            return Ok(OriginObservation::Unknown("origin_binding_changed"));
        }
        if let Some(old) = previous {
            if !facts.same_operation(old) {
                return Ok(OriginObservation::Unknown("origin_operation_changed"));
            }
            if index == 3 && !facts.same_completed_payload(old) {
                return Ok(OriginObservation::Unknown("origin_completion_changed"));
            }
        }
        previous = Some(facts);
    }
    // A size check precedes the fold and requires at least one complete frame.
    Ok(OriginObservation::Observed(previous.unwrap()))
}
