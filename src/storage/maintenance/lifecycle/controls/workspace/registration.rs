use super::startup::WorkspaceStartupBinding;
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;

mod authority;
mod create;
mod recover;
mod update;
mod verify;

/// Persisted workspace registration used with the caller's live authorities.
#[derive(Debug)]
pub(crate) struct WorkspaceRegistration {
    startup: WorkspaceStartupBinding,
    domain: ReferenceDomain,
}

impl WorkspaceRegistration {
    fn new(startup: WorkspaceStartupBinding, domain: &ReferenceDomain) -> Self {
        Self {
            startup,
            domain: domain.clone(),
        }
    }

    pub(crate) fn startup_binding(&self) -> WorkspaceStartupBinding {
        // The launcher borrows these persisted identities as a snapshot and
        // takes a fresh startup gate before using them.
        self.startup.clone()
    }

    pub(crate) fn domain(&self) -> &ReferenceDomain {
        &self.domain
    }
}

impl WorkspaceRegistration {
    pub(in crate::storage::maintenance) fn finished_worker(&self) -> Option<&std::path::Path> {
        (self.startup.scope.kind == 2
            && self.revalidate().ok()?
            && self.terminal_complete().ok()?)
        .then_some(&self.startup.root)
    }

    pub(in crate::storage::maintenance) fn owns_terminal(
        &self,
        terminal: &super::terminal::PreparedTerminalWorkspace,
    ) -> bool {
        let scope = terminal.origin_scope();
        scope.root == self.startup.scope.root
            && scope.incarnation == self.startup.scope.nonce
            && scope.registration == self.startup.scope_file
    }
}
