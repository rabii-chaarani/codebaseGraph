use std::fs::File;

use crate::storage::{
    locks::{
        read_fixed_control, FixedControlError as Error, FixedControlKind as Kind,
        FixedControlProblem as Problem, FixedFileStamp,
    },
    maintenance::collection::budget::ReservedBytes,
};

use super::{CanonicalEpochFrame, REFERENCE_EPOCH_SIZE};

pub(super) fn compare(
    frame: &CanonicalEpochFrame<'_>,
    file: &mut File,
    read: &mut ReservedBytes,
    expected_bytes: &[u8],
    mismatch: Problem,
) -> Result<(), Error> {
    let stamp = FixedFileStamp::capture(file, Kind::File)?;
    if stamp.identity() != frame.expected.file || stamp.len() != REFERENCE_EPOCH_SIZE as u64 {
        return Err(Error::Invalid(Problem::Changed));
    }
    read_fixed_control(file, &stamp, read)?;
    if &read.as_slice()[..REFERENCE_EPOCH_SIZE] != expected_bytes {
        return Err(Error::Invalid(mismatch));
    }
    Ok(())
}
