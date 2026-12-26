use super::{CandidateError, Context, MemoryBox};
use crate::storage::locks::{FileIdentity, RootedDirectory};
use crate::storage::maintenance::collection::candidate::{
    io,
    terminal::path::{find_workspace_parent, workspace_parent, WorkspaceParentPath},
};

pub(super) struct Parent {
    pub(super) directory: Option<RootedDirectory>,
    pub(super) path: MemoryBox<WorkspaceParentPath>,
}

impl Context<'_> {
    pub(super) fn reopen_parent(
        &self,
        identity: FileIdentity,
    ) -> Result<Option<Parent>, CandidateError> {
        let Some(path) = find_workspace_parent(self.root, identity, self.memory, self.cancel)?
        else {
            return Ok(None);
        };
        let directory = workspace_parent(self.root, &path).map_err(io)?;
        Ok(Some(Parent { directory, path }))
    }
}
