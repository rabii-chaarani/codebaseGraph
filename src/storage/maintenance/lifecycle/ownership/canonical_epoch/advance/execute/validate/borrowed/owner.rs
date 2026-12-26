use std::fs::File;
use std::path::Path;

use crate::storage::locks::{
    FileIdentity, FixedControlError as Error, FixedControlKind as Kind,
    FixedControlProblem as Problem, FixedFileStamp, LockMode,
};

use super::{EpochIo, EpochLock};

pub(super) fn verify(
    path: &Path,
    identity: FileIdentity,
    guard: &EpochLock<'_>,
    io: &mut EpochIo<'_>,
) -> Result<File, Error> {
    let file = io.open(path, Kind::File, false)?;
    let stamp = FixedFileStamp::capture(&file, Kind::File)?;
    if stamp.identity() != identity || !guard.matches_fixed_current(&stamp, LockMode::Exclusive)? {
        return Err(Error::Invalid(Problem::GuardMismatch));
    }
    Ok(file)
}
