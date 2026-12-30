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

impl PreparedWorkspaceRemoval {
    pub(in crate::storage::maintenance) fn matches_terminal(
        &self,
        scope: &crate::storage::maintenance::lifecycle::controls::WorkspaceRemovalScope,
    ) -> bool {
        self.spec.root == scope.root
            && self.spec.nonce == scope.nonce
            && self.spec.kind == scope.kind
    }
}
