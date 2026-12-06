use super::{PreparedTerminalWorkspace, TerminalScopeFrame, TerminalWorkspaceLease};
use crate::storage::maintenance::lifecycle::controls::WorkspaceOriginScope;

impl TerminalScopeFrame {
    fn origin_scope(&self) -> WorkspaceOriginScope {
        WorkspaceOriginScope {
            root: self.scope.root,
            coordination: self.scope.owner,
            registration: self.scope_file().expect("mandatory workspace binding"),
            publication_binding: self.scope.publication_binding,
            incarnation: self.scope.nonce,
            registry: self.scope.origins,
        }
    }
}

impl PreparedTerminalWorkspace {
    pub(crate) fn origin_scope(&self) -> WorkspaceOriginScope {
        self.frame.origin_scope()
    }
}

impl TerminalWorkspaceLease<'_> {
    pub(crate) fn origin_scope(&self) -> WorkspaceOriginScope {
        self.frame.origin_scope()
    }
}
