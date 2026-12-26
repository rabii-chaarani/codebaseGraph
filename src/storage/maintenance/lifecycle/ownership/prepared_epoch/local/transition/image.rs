use std::fs::File;

use crate::storage::locks::{FixedControlError as Error, FixedControlKind as Kind};

use super::super::super::super::REFERENCE_EPOCH_SIZE;
use super::{CanonicalEpochAdvance, CanonicalEpochFrame, LocalIo};

use crate::storage::maintenance::lifecycle::ownership::canonical_epoch::io::current;
mod patch;
pub(super) mod write;

pub(super) fn prepare(
    frame: &CanonicalEpochFrame<'_>,
    io: &mut LocalIo<'_>,
) -> Result<(File, CanonicalEpochAdvance), Error> {
    let mut file = io.open(frame.paths.epoch, Kind::File, true)?;
    current::read_current(frame, &mut file, io.read)?;
    let advance = patch::advance(
        &mut io.read.as_mut_slice()[..REFERENCE_EPOCH_SIZE],
        &frame.bytes[..REFERENCE_EPOCH_SIZE],
    )?;
    Ok((file, advance))
}
