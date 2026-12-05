use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_legacy_bootstrap::{checked_entry, PreparedLegacyScope};
use std::fs::File;

pub(in crate::storage::maintenance_legacy_bootstrap::enrollment) struct Pins {
    pub(super) member: File,
    pub(super) artifact: File,
    pub(in crate::storage::maintenance_legacy_bootstrap::enrollment) repository: File,
    pub(super) root: File,
}

pub(super) fn open(
    prepared: &mut PreparedLegacyScope,
    grant: &mut MutationGrant,
) -> Result<Pins, FixedControlError> {
    let location = &prepared.location;
    let captured = &mut prepared.captured;
    let scratch = &mut captured.scratch;
    let entries = &captured.entries;
    let root = checked_entry(&location.root, entries[0], scratch, grant)?;
    let repository = checked_entry(&captured.repository, entries[1], scratch, grant)?;
    let artifact = checked_entry(&location.artifact, entries[2], scratch, grant)?;
    let member = checked_entry(&location.member, entries[3], scratch, grant)?;
    Ok(Pins {
        member,
        artifact,
        repository,
        root,
    })
}
