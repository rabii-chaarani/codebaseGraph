mod fold;
mod payload;

use super::super::super::super::locks::FixedFileStamp;
use super::super::{history::ReceiptBinding, OriginObservation, FRAME, MAX_BYTES};
use crate::error::NativeError;
use std::fs::File;
use std::io::Read;

pub(super) fn read(
    file: &File,
    before: FixedFileStamp,
    binding: &ReceiptBinding,
    payload: &File,
    cancel: &dyn Fn() -> bool,
) -> Result<OriginObservation, NativeError> {
    if !(FRAME as u64..=MAX_BYTES as u64).contains(&before.len()) {
        return Ok(OriginObservation::Unknown(
            "origin_size_or_unbound_creation",
        ));
    }
    let mut bytes = [0; MAX_BYTES];
    let image = &mut bytes[..before.len() as usize];
    (&*file).read_exact(image)?;
    let mut frames = image.chunks_exact(FRAME);
    let observation = fold::observe(&mut frames, binding, payload)?;
    let OriginObservation::Observed(facts) = observation else {
        return Ok(observation);
    };
    payload::verify(facts, frames.remainder(), payload, cancel)
}
