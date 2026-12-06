use std::path::{Path, PathBuf};

use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
    crate::storage::maintenance::collection::budget::ResourceLimit,
};

use super::prepare::prepare_workspace_root_removal_boxed;
use super::prepared::PreparedWorkspaceRemoval;

mod observation;
mod registry;

/// Main runtime supplies its actual configured StateRoot for Direct runs;
/// Managed and raw-pair worker/phase registries derive from the exact domain.
/// The durable parent-path hash+identity still have to match the resulting path.
pub(crate) fn prepare_pending_workspace_root_removal_for_target(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<PreparedWorkspaceRemoval>>, FixedControlError> {
    prepare_pending_workspace_root_removal_in(domain, Some(&target.state_root), memory)
}
#[cfg(test)]
pub(crate) fn prepare_pending_workspace_root_removal(
    domain: &ReferenceDomain,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<PreparedWorkspaceRemoval>>, FixedControlError> {
    prepare_pending_workspace_root_removal_in(domain, None, memory)
}
#[inline(never)]
fn prepare_pending_workspace_root_removal_in(
    domain: &ReferenceDomain,
    state_root: Option<&Path>,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<PreparedWorkspaceRemoval>>, FixedControlError> {
    let Some(path) = pending_workspace_path(domain, state_root, memory)? else {
        return Ok(None);
    };
    prepare_workspace_root_removal_boxed(&path, domain, None, memory).map(Some)
}

#[inline(never)]
fn pending_workspace_path(
    domain: &ReferenceDomain,
    state_root: Option<&Path>,
    memory: &CleanupMemory,
) -> Result<Option<PathBuf>, FixedControlError> {
    let size = domain
        .artifact_root()
        .as_os_str()
        .as_encoded_bytes()
        .len()
        .checked_add(state_root.map_or(0, |root| root.as_os_str().as_encoded_bytes().len()))
        .and_then(|bytes| bytes.checked_mul(8))
        .and_then(|bytes| bytes.checked_add(16384))
        .ok_or(FixedControlError::Resource(
            ResourceLimit::ArithmeticOverflow,
        ))?;
    let _reservation = memory.reserve(size).map_err(FixedControlError::Resource)?;
    observation::load(domain, state_root, memory)
}
