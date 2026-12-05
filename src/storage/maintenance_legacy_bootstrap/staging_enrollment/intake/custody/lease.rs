mod check;

use super::PreparedLegacyStagingScope;
use crate::storage::locks::{FixedControlError, FixedLockedFile, RootedDirectory};
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_legacy_bootstrap::{
    init_coordination, init_owner_coordination, lock_entry, Entry,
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
