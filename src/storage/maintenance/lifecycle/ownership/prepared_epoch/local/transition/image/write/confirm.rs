use std::fs::File;
use std::io::Read;

use crate::storage::locks::{
    open_fixed_control, FixedControlError as Error, FixedControlKind as Kind,
    FixedControlProblem as Problem, FixedControlScratch, FixedFileStamp,
};

use super::super::super::super::super::super::REFERENCE_EPOCH_SIZE;
use super::CanonicalEpochFrame;

pub(super) fn readback(
    frame: &CanonicalEpochFrame<'_>,
    expected: &[u8],
    scratch: &mut FixedControlScratch,
) -> Result<File, Error> {
    // The caller reserved this independent reopen before changing the epoch.
    let mut file = open_fixed_control(frame.paths.epoch, Kind::File, false, scratch)?;
    if FixedFileStamp::capture(&file, Kind::File)?.identity() != frame.expected.file {
        return Err(Error::Invalid(Problem::Changed));
    }
    let mut verify = [0u8; REFERENCE_EPOCH_SIZE];
    file.read_exact(&mut verify)?;
    if verify != expected {
        return Err(Error::Invalid(Problem::Changed));
    }
    Ok(file)
}
