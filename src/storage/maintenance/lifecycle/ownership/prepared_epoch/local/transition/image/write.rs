use std::fs::File;

use crate::storage::locks::FixedControlError as Error;

use super::super::super::super::super::{canonical_epoch::io::persist, REFERENCE_EPOCH_SIZE};
use super::{CanonicalEpochFrame, LocalIo};

mod confirm;

pub(in crate::storage::maintenance::lifecycle::ownership::prepared_epoch::local::transition) fn write(
    frame: &CanonicalEpochFrame<'_>,
    epoch: &mut File,
    effect_entries: usize,
    io: &mut LocalIo<'_>,
) -> Result<File, Error> {
    let bytes = &io.read.as_slice()[..REFERENCE_EPOCH_SIZE];
    persist::image(bytes, epoch, effect_entries, io.grant)?;
    let file = confirm::readback(frame, bytes, io.scratch)?;
    io.grant.check_time()?;
    Ok(file)
}
