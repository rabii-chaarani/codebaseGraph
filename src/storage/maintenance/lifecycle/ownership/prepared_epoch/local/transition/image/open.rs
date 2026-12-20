use std::fs::File;

use crate::storage::{locks, maintenance::collection::budget};

use super::super::super::super::super::REFERENCE_EPOCH_SIZE;
use super::CanonicalEpochFrame;

pub(super) fn read_current(
    frame: &CanonicalEpochFrame<'_>,
    file: &mut File,
    read: &mut budget::ReservedBytes,
) -> Result<(), locks::FixedControlError> {
    let stamp = locks::FixedFileStamp::capture(file, locks::FixedControlKind::File)?;
    if stamp.identity() != frame.expected.file || stamp.len() != REFERENCE_EPOCH_SIZE as u64 {
        return Err(locks::FixedControlError::Invalid(
            locks::FixedControlProblem::Changed,
        ));
    }
    locks::read_fixed_control(file, &stamp, read)?;
    Ok(())
}
