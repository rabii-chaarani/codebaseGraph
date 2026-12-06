use std::path::Path;

use crate::storage::locks::{
    FileIdentity, FixedControlError as Error, FixedControlKind as Kind,
    FixedControlProblem as Problem, FixedFileStamp, FixedLockedFile, LockMode,
};

use super::super::{CanonicalEpochFrame, EpochIo};

pub(in crate::storage::maintenance::lifecycle::ownership::canonical_epoch::advance::execute) struct OwnedControls
{
    _serial: FixedLockedFile,
    _activity: FixedLockedFile,
}

pub(in crate::storage::maintenance::lifecycle::ownership::canonical_epoch::advance::execute) fn lock(
    frame: &CanonicalEpochFrame<'_>,
    io: &mut EpochIo<'_>,
) -> Result<OwnedControls, Error> {
    let expected = &frame.expected.record;
    let activity = exact(frame.paths.activity, expected.activity, io)?;
    let serial = exact(frame.paths.serial, expected.serial, io)?;
    Ok(OwnedControls {
        _serial: serial,
        _activity: activity,
    })
}

fn exact(
    path: &Path,
    expected: FileIdentity,
    io: &mut EpochIo<'_>,
) -> Result<FixedLockedFile, Error> {
    let file = io.open(path, Kind::File, true)?;
    let locked = FixedLockedFile::try_lock(file, LockMode::Exclusive)?
        .ok_or(Error::Invalid(Problem::Busy))?;
    if FixedFileStamp::capture(locked.file(), Kind::File)?.identity() != expected {
        return Err(Error::Invalid(Problem::Changed));
    }
    Ok(locked)
}
