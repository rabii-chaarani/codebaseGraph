use super::{PreparedTerminalWorkspace, TerminalScopeFrame, TerminalWorkspaceLease};
use crate::storage::locks::FileIdentity;

#[derive(Clone, Copy)]
pub(crate) struct WorkspaceRemovalScope {
    pub(crate) kind: u8,
    pub(crate) root: FileIdentity,
    pub(crate) parent: FileIdentity,
    pub(crate) nonce: [u8; 32],
    pub(crate) startup_gate: FileIdentity,
    pub(crate) parent_reference: (FileIdentity, FileIdentity, [u8; 32], FileIdentity),
    pub(crate) directories: [Option<(FileIdentity, [u8; 32])>; 3],
}

impl TerminalScopeFrame {
    fn removal_scope(&self) -> WorkspaceRemovalScope {
        let scope = &self.scope;
        let directories = scope.created_directories;
        WorkspaceRemovalScope {
            kind: scope.kind,
            root: scope.root,
            parent: scope.registry,
            nonce: scope.nonce,
            startup_gate: scope.startup_gate,
            parent_reference: (
                scope.parent_root,
                scope.parent_coordination,
                scope.parent_nonce,
                scope.parent_cohort,
            ),
            directories: [
                Some((scope.origins, scope.origins_nonce)),
                directories.map(|entry| (entry[0].identity, entry[0].nonce)),
                directories.map(|entry| (entry[1].identity, entry[1].nonce)),
            ],
        }
    }
}

impl PreparedTerminalWorkspace {
    pub(crate) fn removal_scope(&self) -> WorkspaceRemovalScope {
        self.frame.removal_scope()
    }
}

impl TerminalWorkspaceLease<'_> {
    pub(crate) fn removal_scope(&self) -> WorkspaceRemovalScope {
        self.frame.removal_scope()
    }
}
