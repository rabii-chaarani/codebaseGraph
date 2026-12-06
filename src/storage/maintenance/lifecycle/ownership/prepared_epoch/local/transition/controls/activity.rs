use std::path::Path;

use crate::storage::locks::{
    FixedControlError as Error, FixedControlKind as Kind, FixedControlProblem as Problem,
    FixedLockedFile, LockMode,
};

use super::LocalIo;

pub(super) fn lock(
    path: &Path,
    mode: LockMode,
    write: bool,
    io: &mut LocalIo<'_>,
) -> Result<FixedLockedFile, Error> {
    let file = io.open(path, Kind::File, write)?;
    FixedLockedFile::try_lock(file, mode)?.ok_or(Error::Invalid(Problem::Busy))
}
