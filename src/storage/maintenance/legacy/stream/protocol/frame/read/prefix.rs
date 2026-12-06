use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::legacy::stream::protocol::wire::integer::num;
use {
    crate::storage::maintenance::legacy::stream::protocol::frame::geometry::length as frame_length,
    crate::storage::maintenance::legacy::stream::protocol::frame::geometry::FRAME_PREFIX,
};

pub(super) fn length(
    prefix: &[u8; FRAME_PREFIX],
    offset: u64,
    end: u64,
) -> Result<usize, FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    if &prefix[..8] != b"CGLGFR01" || prefix[9..16].iter().any(|byte| *byte != 0) {
        return Err(invalid());
    }
    let payload = usize::try_from(num(&prefix[56..])).map_err(|_| invalid())?;
    let len = frame_length(payload)?;
    if offset.checked_add(len as u64).is_none_or(|next| next > end) {
        return Err(invalid());
    }
    Ok(len)
}
