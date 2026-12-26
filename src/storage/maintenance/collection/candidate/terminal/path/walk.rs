mod cursor;
mod walk_state;

use super::super::super::{CandidateError, CleanupMemory, MemoryBox, RootedDirectory};
use super::{WorkspaceParentPath, WORKSPACE_PATH_DEPTH};
use crate::storage::locks::FileIdentity;
use walk_state::Walk;

/// Bounded depth-first discovery. Charge every retained directory and scratch buffer before walking.
#[inline(never)]
pub(in crate::storage::maintenance::collection::candidate) fn find_workspace_parent(
    root: &RootedDirectory,
    wanted: FileIdentity,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<Option<MemoryBox<WorkspaceParentPath>>, CandidateError> {
    let mut walk = Walk::allocate(memory)?;
    if root.identity() == wanted {
        return Ok(walk.path.take());
    }
    let mut depth = 0;
    loop {
        if cancel() {
            return Err(CandidateError::Cancelled);
        }
        match walk.next(root, &mut depth, wanted)? {
            cursor::Step::Found => return Ok(walk.path.take()),
            cursor::Step::Done => return Ok(None),
            cursor::Step::Continue => {}
        }
    }
}
