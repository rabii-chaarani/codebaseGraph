mod file;

use crate::storage::locks::{FixedControlError, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;
use std::fs::File;
use {
    crate::storage::maintenance::legacy::bootstrap::Entry,
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope,
};

pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) struct State {
    pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) file: File,
    pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) created: bool,
}

pub(super) fn open(
    prepared: &mut PreparedLegacyScope,
    root: &RootedDirectory,
    entry: Entry,
    grant: &mut MutationGrant,
) -> Result<State, FixedControlError> {
    grant.take_entry()?;
    let (file, created) = file::open(prepared, root, entry.stamp)?;
    Ok(State { file, created })
}
