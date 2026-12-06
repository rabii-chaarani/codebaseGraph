use super::super::super::observation::{observe_source_snapshot, Observation};
use std::fs::File;
use {crate::storage::locks::FixedControlError, crate::storage::locks::RootedDirectory};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};

#[inline(never)]
pub(super) fn source_snapshot_boxed(
    root: &RootedDirectory,
    gate: &File,
    state: &File,
    owner_name: &[u8],
    owner: &File,
    memory: &CleanupMemory,
) -> Result<MemoryBox<Observation>, FixedControlError> {
    let observed = observe_source_snapshot(root, gate, state, owner_name, owner, true)?;
    MemoryBox::new(observed, memory).map_err(FixedControlError::Resource)
}
