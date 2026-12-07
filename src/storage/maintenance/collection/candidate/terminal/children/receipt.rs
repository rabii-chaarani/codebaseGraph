mod decode;

use super::super::super::key::lower_hex;
use super::super::super::workspace_scope_matches;
use super::{CleanupMemory, FileIdentity, RootedDirectory, WorkspaceOriginScope};

pub(super) fn address(name: &[u8]) -> bool {
    name.len() == 64 && lower_hex(name)
}

pub(super) fn blocks(
    registry: &RootedDirectory,
    name: &[u8],
    parent: FileIdentity,
    scope: WorkspaceOriginScope,
    memory: &CleanupMemory,
) -> bool {
    // A malformed child receipt is a conservative veto even if the child payload is gone.
    decode::facts(registry, name, memory)
        .is_none_or(|fact| workspace_scope_matches(&fact, scope) && fact.binding.parent == parent)
}
