use crate::storage::locks::{
    FixedControlError, FixedControlProblem as Problem, FixedLockedFile, LockMode,
};
use crate::storage::maintenance::legacy::guard::invalid;
use std::fs::File;

pub(super) fn exclusive(file: File) -> Result<FixedLockedFile, FixedControlError> {
    FixedLockedFile::try_lock(file, LockMode::Exclusive)?.ok_or_else(|| invalid(Problem::Busy))
}
