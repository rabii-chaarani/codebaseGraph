use super::{PreparedTerminalWorkspace, TerminalWorkspaceLease};
use crate::storage::locks::RootedDirectory;
use std::path::Path;

impl PreparedTerminalWorkspace {
    pub(crate) fn root(&self) -> &Path {
        &self.frame.root
    }

    /// SourceE is the original sealed source, distinct from the current or admission epoch.
    #[allow(clippy::misnamed_getters)]
    pub(crate) fn source_epoch(&self) -> u64 {
        self.frame.control.sealed_source
    }

    pub(crate) fn admission_epoch(&self) -> u64 {
        self.frame.control.admission_epoch
    }
}

impl TerminalWorkspaceLease<'_> {
    pub(crate) fn directory(&self) -> &RootedDirectory {
        self.directory
    }

    /// SourceE is the original sealed source, distinct from the current or admission epoch.
    #[allow(clippy::misnamed_getters)]
    pub(crate) fn source_epoch(&self) -> u64 {
        self.frame.control.sealed_source
    }

    pub(crate) fn admission_epoch(&self) -> u64 {
        self.frame.control.admission_epoch
    }

    #[cfg(test)]
    pub(crate) fn root_identity(&self) -> crate::storage::locks::FileIdentity {
        self.frame.scope.root
    }
}
