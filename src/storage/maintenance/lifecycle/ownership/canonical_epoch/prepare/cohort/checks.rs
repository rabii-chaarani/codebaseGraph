use crate::storage::locks::{FixedControlError as Error, FixedControlProblem as Problem};
use crate::storage::maintenance::collection::budget::ReservedBytes;

use super::super::super::super::{ReferenceEpoch, REFERENCE_EPOCH_SIZE};

pub(super) fn next(
    expected: &ReferenceEpoch,
    prepared: &ReservedBytes,
    read: &ReservedBytes,
) -> Result<u64, Error> {
    if !expected.record.covered || expected.record.version != 2 {
        return Err(Error::Invalid(Problem::InvalidRecord));
    }
    let next = expected
        .record
        .counter
        .checked_add(1)
        .ok_or(Error::Invalid(Problem::EpochExhausted))?;
    if prepared.as_slice().len() < 2 * REFERENCE_EPOCH_SIZE
        || read.as_slice().len() < REFERENCE_EPOCH_SIZE
    {
        return Err(Error::Invalid(Problem::BufferTooSmall));
    }
    Ok(next)
}
