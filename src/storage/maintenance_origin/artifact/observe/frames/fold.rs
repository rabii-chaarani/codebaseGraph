use super::super::super::super::super::locks::file_identity;
use super::super::super::{codec::decode, history::ReceiptBinding, OriginFacts, OriginObservation};
use crate::error::NativeError;
use std::fs::File;
use std::slice::ChunksExact;

pub(super) fn observe(
    frames: &mut ChunksExact<'_, u8>,
    binding: &ReceiptBinding,
    payload: &File,
) -> Result<OriginObservation, NativeError> {
    let mut previous: Option<OriginFacts> = None;
    for (index, image) in frames.enumerate() {
        let Some(facts) = decode(image.try_into().unwrap()) else {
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
