use super::{CanonicalEpochFrame, REFERENCE_EPOCH_SIZE};
use crate::storage::{
    locks::{FixedControlError as Error, FixedControlProblem as Problem},
    maintenance::{
        collection::budget::ReservedBytes,
        lifecycle::ownership::canonical_epoch::io::current::read_current,
    },
};
use std::fs::File;

pub(super) fn compare(
    frame: &CanonicalEpochFrame<'_>,
    file: &mut File,
    read: &mut ReservedBytes,
    expected_bytes: &[u8],
    mismatch: Problem,
) -> Result<(), Error> {
    read_current(frame, file, read)?;
    if &read.as_slice()[..REFERENCE_EPOCH_SIZE] != expected_bytes {
        return Err(Error::Invalid(mismatch));
    }
    Ok(())
}
