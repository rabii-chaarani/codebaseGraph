mod allocate;
mod reopen;
mod walk;

use super::super::locks;

pub(in crate::storage::maintenance::collection::candidate) use reopen::workspace_parent;
pub(in crate::storage::maintenance::collection::candidate) use walk::find_workspace_parent;

const WORKSPACE_PATH_DEPTH: usize = 16;
#[derive(Clone, Copy)]
pub(in crate::storage::maintenance::collection::candidate) struct WorkspaceParentPath {
    pub(in crate::storage::maintenance::collection::candidate) names:
        [[u8; 255]; WORKSPACE_PATH_DEPTH],
    pub(in crate::storage::maintenance::collection::candidate) lengths: [u8; WORKSPACE_PATH_DEPTH],
    pub(in crate::storage::maintenance::collection::candidate) identities:
        [Option<locks::FileIdentity>; WORKSPACE_PATH_DEPTH],
    pub(in crate::storage::maintenance::collection::candidate) depth: usize,
}
