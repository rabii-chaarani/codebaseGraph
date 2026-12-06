use crate::storage::locks::{FixedControlError as Error, FixedControlScratch};
use crate::storage::maintenance::collection::budget::MutationGrant;

use super::{CanonicalEpochAdvance, CanonicalEpochFrame, EpochLock};

mod change;
mod grant_io;
mod validate;

pub(super) use grant_io::EpochIo;

pub(super) fn transition(
    frame: &CanonicalEpochFrame<'_>,
    writer: EpochLock<'_>,
    root_use: EpochLock<'_>,
    mut io: EpochIo<'_>,
    effect_entries: usize,
    validate: &mut impl FnMut(&mut FixedControlScratch, &mut MutationGrant) -> Result<(), Error>,
    apply: &mut impl FnMut(CanonicalEpochAdvance, &mut MutationGrant) -> Result<(), Error>,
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
