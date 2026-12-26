use std::path::Path;

use super::PreparedWorkspaceRemoval;

impl PreparedWorkspaceRemoval {
    pub(crate) fn is_initial(&self) -> bool {
        self.initial
    }

    pub(crate) fn root(&self) -> &Path {
        &self.paths.root
    }
}
