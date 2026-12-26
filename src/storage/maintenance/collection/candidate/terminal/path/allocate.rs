use super::super::super::{CandidateError, CleanupMemory, MemoryBox};
use super::{WorkspaceParentPath, WORKSPACE_PATH_DEPTH};

impl Default for WorkspaceParentPath {
    fn default() -> Self {
        Self {
            names: [[0; 255]; WORKSPACE_PATH_DEPTH],
            lengths: [0; WORKSPACE_PATH_DEPTH],
            identities: [None; WORKSPACE_PATH_DEPTH],
            depth: 0,
        }
    }
}

#[inline(never)]
pub(super) fn path(
    memory: &CleanupMemory,
) -> Result<MemoryBox<WorkspaceParentPath>, CandidateError> {
    MemoryBox::new(WorkspaceParentPath::default(), memory)
        .map_err(|_| CandidateError::ResourceLimit)
}
