use std::fs::File;

use crate::storage::{
    locks::{
        read_fixed_control, FixedControlError as Error, FixedControlKind as Kind,
        FixedControlProblem as Problem, FixedFileStamp,
    },
    maintenance::collection::budget::ReservedBytes,
};

use super::super::super::super::super::REFERENCE_EPOCH_SIZE;
use super::CanonicalEpochFrame;

pub(super) fn read_current(
    frame: &CanonicalEpochFrame<'_>,
    file: &mut File,
    read: &mut ReservedBytes,
) -> Result<(), Error> {
    let stamp = FixedFileStamp::capture(file, Kind::File)?;
    if stamp.identity() != frame.expected.file || stamp.len() != REFERENCE_EPOCH_SIZE as u64 {
        return Err(Error::Invalid(Problem::Changed));
    }
    read_fixed_control(file, &stamp, read)?;
    Ok(())
}
