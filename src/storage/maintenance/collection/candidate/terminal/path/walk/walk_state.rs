mod open;

use super::{MemoryBox, RootedDirectory, WorkspaceParentPath, WORKSPACE_PATH_DEPTH};

pub(super) struct Walk {
    pub(super) dirs: [Option<RootedDirectory>; WORKSPACE_PATH_DEPTH],
    pub(super) last: [[u8; 255]; WORKSPACE_PATH_DEPTH],
    pub(super) lens: [u8; WORKSPACE_PATH_DEPTH],
    pub(super) path: Option<MemoryBox<WorkspaceParentPath>>,
    pub(super) scratch: [u8; 4096],
}
