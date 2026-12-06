use super::read;
use crate::storage::locks::{
    FixedControlError, FixedControlProblem as Problem, FixedControlScratch, FixedLockedFile,
    LockMode,
};
use crate::storage::maintenance::legacy::guard::invalid;
use std::path::Path;

pub(super) fn shared(
    path: &Path,
    scratch: &mut FixedControlScratch,
) -> Result<Option<FixedLockedFile>, FixedControlError> {
    let Some(file) = read::file(path, scratch)? else {
        return Ok(None);
    };
    let gate =
        FixedLockedFile::try_lock(file, LockMode::Shared)?.ok_or_else(|| invalid(Problem::Busy))?;
    Ok(Some(gate))
}
