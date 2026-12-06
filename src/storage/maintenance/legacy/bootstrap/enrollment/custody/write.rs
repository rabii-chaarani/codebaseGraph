mod controls;
mod entries;
mod writer;

use crate::storage::locks::{FixedControlError, FixedLockedFile, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;
use entries::Controls;
use {
    crate::storage::maintenance::legacy::bootstrap::Entry,
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope,
};

pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) struct WriteGuards {
    pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) owner: FixedLockedFile,
    pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) gate: FixedLockedFile,
    pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) writer: FixedLockedFile,
}

pub(super) fn acquire(
    prepared: &mut PreparedLegacyScope,
    root: &RootedDirectory,
    may_create: bool,
    grant: &mut MutationGrant,
) -> Result<(WriteGuards, Entry), FixedControlError> {
    let entries = entries::capture(prepared, may_create)?;
    let writer = writer::acquire(prepared, root, grant)?;
    let (gate, owner) = controls::acquire(prepared, root, &entries, grant)?;
    let write = WriteGuards {
        owner,
        gate,
        writer,
    };
    Ok((write, entries.state))
}
