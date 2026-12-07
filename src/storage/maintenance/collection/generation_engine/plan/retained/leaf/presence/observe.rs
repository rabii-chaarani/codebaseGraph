use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::{FileIdentity, FixedControlError, RootedDirectory};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::inspection::projection::project_binding;

use super::super::super::super::super::errors::changed;
use super::{exists, LeafSite};

pub(in crate::storage::maintenance::collection::generation_engine::plan::retained::leaf) fn observe(
    target: &MaintenanceTarget,
    identity: FileIdentity,
    tombstone: &[u8; 73],
    memory: &CleanupMemory,
) -> Result<LeafSite, FixedControlError> {
    let binding = project_binding(target, memory).map_err(|_| changed())?;
    let managed = RootedDirectory::open_readonly_root(&binding.storage, identity)?;
    let detached = exists(&managed, tombstone)?;
    Ok(LeafSite {
        _binding: binding,
        managed,
        detached,
    })
}
