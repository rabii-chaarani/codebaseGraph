use super::super::super::super::locks::{FixedControlError, RootedDirectory};
use super::super::super::super::maintenance_budget::{CleanupMemory, MemoryBox};
use super::super::super::observation::{observe_source_snapshot, Observation};
use std::fs::File;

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
