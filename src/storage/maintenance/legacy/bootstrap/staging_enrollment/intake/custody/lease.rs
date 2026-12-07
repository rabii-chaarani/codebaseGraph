mod check;

use super::PreparedLegacyStagingScope;
use crate::storage::locks::{FixedControlError, FixedLockedFile, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;
use {
    crate::storage::maintenance::legacy::bootstrap::init_coordination,
    crate::storage::maintenance::legacy::bootstrap::init_owner_coordination,
    crate::storage::maintenance::legacy::bootstrap::lock_entry,
    crate::storage::maintenance::legacy::bootstrap::Entry,
};

pub(super) fn gate(
    prepared: &mut PreparedLegacyStagingScope,
    entry: Entry,
    root: &RootedDirectory,
    grant: &mut MutationGrant,
) -> Result<FixedLockedFile, FixedControlError> {
    let lock = lock_entry(
        &prepared.paths[0],
        entry,
        root,
        &mut prepared.scratch,
        grant,
    )?;
    check::checked(lock, &prepared.coordination[0], grant, init_coordination)
}

pub(super) fn owner(
    prepared: &mut PreparedLegacyStagingScope,
    entry: Entry,
    root: &RootedDirectory,
    grant: &mut MutationGrant,
) -> Result<FixedLockedFile, FixedControlError> {
    let lock = lock_entry(
        &prepared.paths[2],
        entry,
        root,
        &mut prepared.scratch,
        grant,
    )?;
    check::checked(
        lock,
        &prepared.coordination[1],
        grant,
        init_owner_coordination,
    )
}
