use super::super::super::super::locks::{
    open_fixed_control, FixedControlError, FixedControlKind, FixedControlProblem,
    FixedControlScratch, FixedLockedFile,
};
use super::super::super::super::maintenance_ownership::database_lock_path;
use super::super::SourceAddress;
use super::gate::lock_exclusive;
use std::path::Path;

pub(in crate::storage::maintenance_legacy_guard::reactivate) fn lock_family(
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

pub(in crate::storage::maintenance_legacy_guard::reactivate) fn lock_native(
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
