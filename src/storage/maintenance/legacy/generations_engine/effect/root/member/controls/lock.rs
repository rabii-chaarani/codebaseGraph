use super::super::{FixedControlError, RootAction, RootedDirectory};
use crate::storage::locks::{FixedControlProblem, FixedLockedFile, LockMode};
use crate::storage::maintenance::legacy::generations_engine::invalid;

pub(in super::super) fn lock(
    directory: &RootedDirectory,
    action: &mut RootAction,
) -> Result<(), FixedControlError> {
    for (index, leaf) in action.controls.iter_mut().enumerate() {
        if let Some(leaf) = leaf {
            leaf.stamp
                .recheck(&directory.open_readonly_file(&leaf.name)?)?;
            let guard = FixedLockedFile::try_lock(
                leaf.file.take().ok_or_else(invalid)?,
                LockMode::Exclusive,
            )?
            .ok_or(FixedControlError::Invalid(FixedControlProblem::Busy))?;
            action.held[index] = Some(guard);
        }
    }
    Ok(())
}
