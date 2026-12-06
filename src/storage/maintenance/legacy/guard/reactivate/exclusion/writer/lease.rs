use super::super::super::super::source_file::stamp;
use std::fs::File;
use {
    crate::storage::locks::FixedControlError, crate::storage::locks::FixedControlProblem,
    crate::storage::locks::LockMode, crate::storage::locks::WriterLease,
};

pub(super) fn verify(writer: &WriterLease, file: &File) -> Result<(), FixedControlError> {
    let stamp = stamp(file)?;
    let changed = || FixedControlError::Invalid(FixedControlProblem::Changed);
    if !writer
        .matches_fixed_current(&stamp, LockMode::Exclusive)
        .map_err(|_| changed())?
    {
        return Err(changed());
    }
    Ok(())
}
