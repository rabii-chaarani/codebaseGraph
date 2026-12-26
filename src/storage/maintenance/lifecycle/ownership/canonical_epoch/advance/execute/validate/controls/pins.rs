use std::fs::File;
use std::path::Path;

use crate::storage::locks::{
    FileIdentity, FixedControlError as Error, FixedControlKind as Kind,
    FixedControlProblem as Problem, FixedFileStamp,
};

use super::super::{borrowed::PinnedGuards, CanonicalEpochFrame, EpochIo};

pub(in crate::storage::maintenance::lifecycle::ownership::canonical_epoch::advance::execute) fn pin_cohort(
    frame: &CanonicalEpochFrame<'_>,
    io: &mut EpochIo<'_>,
) -> Result<File, Error> {
    let file = io.open(frame.paths.cohort, Kind::File, false)?;
    frame.cohort.recheck(&file)?;
    Ok(file)
}

pub(in crate::storage::maintenance::lifecycle::ownership::canonical_epoch::advance::execute) fn recheck(
    frame: &CanonicalEpochFrame<'_>,
    borrowed: &PinnedGuards,
    io: &mut EpochIo<'_>,
) -> Result<File, Error> {
    let expected = &frame.expected.record;
    // Reopen each control address after acquiring both epoch locks.
    for (path, identity) in [
        (frame.paths.writer, borrowed.writer),
        (frame.paths.root_use, borrowed.root_use),
        (frame.paths.activity, expected.activity),
        (frame.paths.serial, expected.serial),
    ] {
        verify(path, Kind::File, identity, io)?;
    }
    verify(frame.paths.root, Kind::Directory, expected.root, io)
}

pub(super) fn verify(
    path: &Path,
    kind: Kind,
    identity: FileIdentity,
    io: &mut EpochIo<'_>,
) -> Result<File, Error> {
    let file = io.open(path, kind, false)?;
    if FixedFileStamp::capture(&file, kind)?.identity() != identity {
        return Err(Error::Invalid(Problem::Changed));
    }
    Ok(file)
}
