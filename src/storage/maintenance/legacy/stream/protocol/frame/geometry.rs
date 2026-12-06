use crate::storage::locks::{FixedControlError, FixedControlProblem};

pub(crate) const FRAME_LIMIT: usize = 4096;
pub(in crate::storage::maintenance::legacy::stream) const FRAME_PREFIX: usize = 96;
pub(in crate::storage::maintenance::legacy::stream) const FRAME_FOOTER: usize = 32;

pub(in crate::storage::maintenance::legacy::stream) fn length(
    payload: usize,
) -> Result<usize, FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    let len = payload
        .checked_add(FRAME_PREFIX + FRAME_FOOTER)
        .ok_or_else(invalid)?;
    if len > FRAME_LIMIT {
        return Err(invalid());
    }
    Ok(len)
}
