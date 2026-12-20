use crate::storage::locks::FixedControlError as Error;
use crate::storage::maintenance::lifecycle::ownership::callbacks;

use super::{CanonicalEpochAdvance, CanonicalEpochFrame, EpochLock};

mod change;
mod grant_io;
mod validate;

pub(super) use super::super::io::grant::EpochIo;

pub(super) fn transition(
    frame: &CanonicalEpochFrame<'_>,
    writer: EpochLock<'_>,
    root_use: EpochLock<'_>,
    mut io: EpochIo<'_>,
    effect_entries: usize,
    validate: &mut callbacks::Validate<'_>,
    apply: &mut callbacks::Apply<'_>,
) -> Result<CanonicalEpochAdvance, Error> {
    let mut pins = validate::before(frame, writer, root_use, &mut io)?;
    validate(io.scratch, io.grant)?;
    let (advance, _written) = change::commit(frame, &mut pins.epoch, effect_entries, &mut io)?;
    apply(advance, io.grant)?;
    io.grant.check_time()?;
    // Release the epoch locks after the callback. The caller still owns its
    // borrowed guards and the work that backs the prepared frame.
    drop(pins.owned);
    Ok(advance)
}
