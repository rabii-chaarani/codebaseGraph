use crate::storage::{
    locks::{FixedControlError, FixedLockedFile, RootedDirectory},
    maintenance::{
        collection::budget::MutationGrant,
        legacy::bootstrap::{
            init_coordination, init_owner_coordination, lock_entry, Entry, PreparedLegacyScope,
        },
    },
};

pub(super) fn gate(
    prepared: &mut PreparedLegacyScope,
    root: &RootedDirectory,
    entry: Entry,
    grant: &mut MutationGrant,
) -> Result<FixedLockedFile, FixedControlError> {
    let (gate, created) = lock_entry(
        &prepared.paths.controls[0],
        entry,
        root,
        &mut prepared.captured.scratch,
        grant,
    )?;
    if created {
        init_coordination(gate.file(), &prepared.coordination[0], grant)?;
    }
    Ok(gate)
}

pub(super) fn owner(
    prepared: &mut PreparedLegacyScope,
    root: &RootedDirectory,
    entry: Entry,
    grant: &mut MutationGrant,
) -> Result<FixedLockedFile, FixedControlError> {
    let (owner, created) = lock_entry(
        &prepared.paths.controls[2],
        entry,
        root,
        &mut prepared.captured.scratch,
        grant,
    )?;
    if created {
        init_owner_coordination(owner.file(), &prepared.coordination[1], grant)?;
    }
    Ok(owner)
}
