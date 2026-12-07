mod receipt;

use super::super::{io, CandidateError, CleanupMemory, RootedDirectory};
use crate::storage::locks::FileIdentity;
use crate::storage::maintenance::lifecycle::controls::WorkspaceOriginScope;

#[inline(never)]
pub(in crate::storage::maintenance::collection::candidate) fn workspace_has_child_receipts(
    registry: &RootedDirectory,
    parent: FileIdentity,
    scope: WorkspaceOriginScope,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<bool, CandidateError> {
    let mut found = false;
    let mut scratch = [0; 4096];
    registry
        .visit_entries(&mut scratch, &mut |name| {
            if cancel() {
                return Err(std::io::ErrorKind::Interrupted.into());
            }
            if !found && receipt::address(name) {
                found = receipt::blocks(registry, name, parent, scope, memory);
            }
            Ok(())
        })
        .map_err(io)?;
    Ok(found)
}
