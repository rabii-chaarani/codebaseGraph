use std::fs::File;

use crate::storage::locks::{FixedControlError as Error, FixedControlProblem as Problem};

use super::super::super::super::REFERENCE_EPOCH_SIZE;
use super::super::super::io::persist;

use super::{CanonicalEpochAdvance, CanonicalEpochFrame, EpochIo};

mod read;

pub(super) use read::read_expected;

fn advance(frame: &CanonicalEpochFrame<'_>) -> Result<CanonicalEpochAdvance, Error> {
    let before = frame.expected.record.counter;
    let after = before
        .checked_add(1)
        .ok_or(Error::Invalid(Problem::EpochExhausted))?;
    Ok(CanonicalEpochAdvance { before, after })
}

pub(super) fn commit(
    frame: &CanonicalEpochFrame<'_>,
    file: &mut File,
    effect_entries: usize,
    io: &mut EpochIo<'_>,
) -> Result<(CanonicalEpochAdvance, File), Error> {
    persist::image(
        &frame.bytes[REFERENCE_EPOCH_SIZE..],
        file,
        effect_entries,
        io.grant,
    )?;
    let written = read::read_written(frame, io)?;
    Ok((advance(frame)?, written))
}
