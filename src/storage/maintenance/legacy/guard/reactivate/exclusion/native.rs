use super::super::SourceAddress;
use super::gate::lock_exclusive;
use crate::storage::maintenance::lifecycle::ownership::database_lock_path;
use std::path::Path;
use {
    crate::storage::locks::open_fixed_control, crate::storage::locks::FixedControlError,
    crate::storage::locks::FixedControlKind, crate::storage::locks::FixedControlProblem,
    crate::storage::locks::FixedControlScratch, crate::storage::locks::FixedLockedFile,
};

pub(in crate::storage::maintenance::legacy::guard::reactivate) fn lock_family(
    parent: &Path,
    scratch: &mut FixedControlScratch,
) -> Result<FixedLockedFile, FixedControlError> {
    lock_exclusive(open_fixed_control(
        &parent.join(".database-use-family.lock"),
        FixedControlKind::File,
        true,
        scratch,
    )?)
}

pub(in crate::storage::maintenance::legacy::guard::reactivate) fn lock_native(
    address: &SourceAddress<'_>,
    scratch: &mut FixedControlScratch,
) -> Result<FixedLockedFile, FixedControlError> {
    let (_, path) = database_lock_path(address.database, false)
        .map_err(|_| FixedControlError::Invalid(FixedControlProblem::InvalidRecord))?;
    lock_exclusive(open_fixed_control(
        &path,
        FixedControlKind::File,
        true,
        scratch,
    )?)
}
