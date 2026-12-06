use std::path::Path;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::lifecycle::controls::PreparedTerminalWorkspace;
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};

use super::super::prepared::PreparedWorkspaceRemoval;

mod authority;
mod snapshot;

/// The optional terminal argument is required to create a NEW removal intent.
/// Replay accepts only the already-durable exact parent intent. Neither path
/// adopts a directory from its name, numeric identity, or an Empty observation.
// Retain the existing value API for standalone callers; joined-worker paths use the charged factory.
#[allow(dead_code)]
pub(crate) fn prepare_workspace_root_removal(
    root: &Path,
    domain: &ReferenceDomain,
    terminal: Option<&PreparedTerminalWorkspace>,
    memory: &CleanupMemory,
) -> Result<PreparedWorkspaceRemoval, FixedControlError> {
    prepare_workspace_root_removal_boxed(root, domain, terminal, memory).map(MemoryBox::into_inner)
}

/// Reserve the full path and control layout before resolving an exact intent.
#[inline(never)]
pub(crate) fn prepare_workspace_root_removal_boxed(
    root: &Path,
    domain: &ReferenceDomain,
    terminal: Option<&PreparedTerminalWorkspace>,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedWorkspaceRemoval>, FixedControlError> {
    snapshot::prepare(root, domain, terminal, memory)
}
