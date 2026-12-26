use crate::storage::locks::{
    FixedControlError, FixedControlProblem, FixedFileStamp, FixedLockedFile, LockMode,
    RootedDirectory,
};
use crate::storage::maintenance::collection::budget::MutationGrant;

use super::super::transport::names::SELECTOR;

pub(super) fn lock(
    root: &RootedDirectory,
    stamp: &FixedFileStamp,
    grant: &mut MutationGrant,
) -> Result<FixedLockedFile, FixedControlError> {
    grant.take_entry()?;
    let file = root.open_existing(SELECTOR)?;
    stamp.recheck(&file)?;
    FixedLockedFile::try_lock(file, LockMode::Exclusive)?
        .ok_or(FixedControlError::Invalid(FixedControlProblem::Busy))
}
