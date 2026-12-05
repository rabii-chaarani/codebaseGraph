mod controls;
mod entries;
mod writer;

use crate::storage::locks::{FixedControlError, FixedLockedFile, RootedDirectory};
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_legacy_bootstrap::{Entry, PreparedLegacyScope};
use entries::Controls;

pub(in crate::storage::maintenance_legacy_bootstrap::enrollment) struct WriteGuards {
    pub(in crate::storage::maintenance_legacy_bootstrap::enrollment) owner: FixedLockedFile,
    pub(in crate::storage::maintenance_legacy_bootstrap::enrollment) gate: FixedLockedFile,
    pub(in crate::storage::maintenance_legacy_bootstrap::enrollment) writer: FixedLockedFile,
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
