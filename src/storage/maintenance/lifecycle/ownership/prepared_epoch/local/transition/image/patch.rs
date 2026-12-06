use crate::storage::locks::FixedControlError as Error;

use super::CanonicalEpochAdvance;

mod counter;
mod framing;

pub(super) fn advance(bytes: &mut [u8], template: &[u8]) -> Result<CanonicalEpochAdvance, Error> {
    framing::verify(bytes)?;
    let position = framing::counter_position(bytes, template)?;
    let (before, after, end) = counter::next(bytes, position)?;
    framing::verify_suffix(bytes, end)?;
    counter::write(bytes, position, after);
    Ok(CanonicalEpochAdvance { before, after })
}
