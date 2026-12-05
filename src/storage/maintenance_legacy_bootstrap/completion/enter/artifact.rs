mod identity;

use crate::storage::locks::{
    FixedControlError, FixedControlProblem as Problem, FixedControlScratch, FixedLockedFile,
    LockMode, RootedDirectory,
};
use crate::storage::maintenance_legacy_guard::{invalid, Record};
use std::path::Path;

pub(super) fn lock(
    path: &Path,
    record: &Record,
    scratch: &mut FixedControlScratch,
) -> Result<(Option<RootedDirectory>, Option<FixedLockedFile>), FixedControlError> {
    let artifact = match RootedDirectory::open_fixed(path, record.cache, true, scratch) {
        Ok(directory) => directory,
        Err(FixedControlError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok((None, None));
        }
        Err(error) => return Err(error),
    };
    let guard =
        FixedLockedFile::try_lock(artifact.open_existing(b".use.lock")?, LockMode::Exclusive)?
            .ok_or_else(|| invalid(Problem::Busy))?;
    identity::require(&guard, record.root_use)?;
    Ok((Some(artifact), Some(guard)))
}
