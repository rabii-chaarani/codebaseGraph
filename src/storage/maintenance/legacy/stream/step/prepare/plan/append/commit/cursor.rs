use crate::storage::locks::{FixedControlError, FixedControlProblem};
use {
    crate::storage::maintenance::legacy::stream::protocol::frame::fingerprint::FrameFingerprint,
    crate::storage::maintenance::legacy::stream::protocol::position::StreamPosition,
};

pub(super) fn advance(
    position: &mut StreamPosition,
    length: u64,
    frame: FrameFingerprint,
) -> Result<u64, FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    let offset = position.offset;
    let end = offset.checked_add(frame.len).ok_or_else(invalid)?;
    if !(offset..=end).contains(&length) {
        return Err(invalid());
    }
    position.offset = end;
    position.sequence = position.sequence.checked_add(1).ok_or_else(invalid)?;
    position.digest = frame.digest;
    Ok(offset)
}
