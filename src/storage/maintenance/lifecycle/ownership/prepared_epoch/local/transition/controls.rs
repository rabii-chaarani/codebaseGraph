use crate::storage::locks::{FixedControlError as Error, FixedLockedFile, LockMode};

use super::{CanonicalEpochFrame, LocalIo};

mod activity;
mod root;
mod witnesses;

pub(super) struct LocalGuards {
    _serial: FixedLockedFile,
    _activity: FixedLockedFile,
    _root: Option<FixedLockedFile>,
}

pub(super) fn pin(
    frame: &CanonicalEpochFrame<'_>,
    borrowed_root: Option<&FixedLockedFile>,
    io: &mut LocalIo<'_>,
) -> Result<LocalGuards, Error> {
    let owned_root = root::pin(frame, borrowed_root, io)?;
    let activity = activity::lock(frame.paths.activity, LockMode::Shared, false, io)?;
    let serial = activity::lock(frame.paths.serial, LockMode::Exclusive, true, io)?;
    witnesses::verify(frame, &activity, &serial, io)?;
    Ok(LocalGuards {
        _serial: serial,
        _activity: activity,
        _root: owned_root,
    })
}
