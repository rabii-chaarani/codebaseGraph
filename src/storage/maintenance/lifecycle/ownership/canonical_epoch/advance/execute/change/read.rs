use std::fs::File;

use crate::storage::locks::{
    open_fixed_control, FixedControlError as Error, FixedControlKind as Kind,
    FixedControlProblem as Problem,
};

use super::super::super::super::super::REFERENCE_EPOCH_SIZE;
use super::{CanonicalEpochFrame, EpochIo};

mod compare;

pub(in crate::storage::maintenance::lifecycle::ownership::canonical_epoch::advance::execute) fn read_expected(
    frame: &CanonicalEpochFrame<'_>,
    io: &mut EpochIo<'_>,
) -> Result<File, Error> {
    let mut file = io.open(frame.paths.epoch, Kind::File, true)?;
    compare::compare(
        frame,
        &mut file,
        io.read,
        &frame.bytes[..REFERENCE_EPOCH_SIZE],
        Problem::EpochMismatch,
    )?;
    Ok(file)
}

pub(super) fn read_written(
    frame: &CanonicalEpochFrame<'_>,
    io: &mut EpochIo<'_>,
) -> Result<File, Error> {
    let mut file = open_fixed_control(frame.paths.epoch, Kind::File, false, io.scratch)?;
    compare::compare(
        frame,
        &mut file,
        io.read,
        &frame.bytes[REFERENCE_EPOCH_SIZE..],
        Problem::Changed,
    )?;
    io.grant.check_time()?;
    Ok(file)
}
