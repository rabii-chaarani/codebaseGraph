use std::fs::File;

use crate::storage::locks::FixedControlError as Error;

use super::{change, CanonicalEpochFrame, EpochIo, EpochLock};

mod borrowed;
mod controls;

use borrowed::PinnedGuards;
use controls::OwnedControls;

pub(super) struct Pins {
    _root: File,
    pub(super) epoch: File,
    _cohort: File,
    pub(super) owned: OwnedControls,
    _borrowed: PinnedGuards,
}

pub(super) fn before(
    frame: &CanonicalEpochFrame<'_>,
    writer: EpochLock<'_>,
    root_use: EpochLock<'_>,
    io: &mut EpochIo<'_>,
) -> Result<Pins, Error> {
    io.check(frame)?;
    let _borrowed = borrowed::pin(frame, writer, root_use, io)?;
    let owned = controls::lock(frame, io)?;
    controls::verify_roots(frame, io)?;
    let _cohort = controls::pin_cohort(frame, io)?;
    let epoch = change::read_expected(frame, io)?;
    let _root = controls::recheck(frame, &_borrowed, io)?;
    Ok(Pins {
        owned,
        epoch,
        _root,
        _cohort,
        _borrowed,
    })
}
