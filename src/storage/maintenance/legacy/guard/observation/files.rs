use super::super::addresses::OWNER;
use super::{observe_source_snapshot, Observation};
use std::fs::File;
use {crate::storage::locks::FixedControlError, crate::storage::locks::RootedDirectory};

pub(in crate::storage) fn observe_files(
    root: &RootedDirectory,
    gate: &File,
    state: &File,
) -> Result<Observation, FixedControlError> {
    observe_files_named(root, gate, state, OWNER)
}
pub(in crate::storage) fn observe_files_named(
    root: &RootedDirectory,
    gate: &File,
    state: &File,
    owner_name: &[u8],
) -> Result<Observation, FixedControlError> {
    let owner = root.open_readonly_file(owner_name)?;
    observe_source_snapshot(root, gate, state, owner_name, &owner, false)
}
