use crate::storage::locks::{
    open_fixed_control, read_fixed_control, FixedControlError as Error, FixedControlKind as Kind,
    FixedControlScratch, FixedFileStamp,
};
use crate::storage::maintenance::collection::budget::ReservedBytes;

use super::super::super::super::REFERENCE_EPOCH_SIZE;
use super::CanonicalEpochFrame;

pub(super) fn matches(
    frame: &CanonicalEpochFrame<'_>,
    read: &mut ReservedBytes,
    scratch: &mut FixedControlScratch,
) -> Result<bool, Error> {
    let cohort = open_fixed_control(frame.paths.cohort, Kind::File, false, scratch)?;
    if frame.cohort.recheck(&cohort).is_err() {
        return Ok(false);
    }
    let mut epoch = open_fixed_control(frame.paths.epoch, Kind::File, false, scratch)?;
    let stamp = FixedFileStamp::capture(&epoch, Kind::File)?;
    if stamp.identity() != frame.expected.file || stamp.len() != REFERENCE_EPOCH_SIZE as u64 {
        return Ok(false);
    }
    read_fixed_control(&mut epoch, &stamp, read)?;
    Ok(read.as_slice()[..REFERENCE_EPOCH_SIZE] == frame.bytes[..REFERENCE_EPOCH_SIZE])
}
