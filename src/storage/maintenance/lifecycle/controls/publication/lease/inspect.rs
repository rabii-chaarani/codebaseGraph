use super::{CommitFact, RootPublicationLease, RootedDirectory};
use std::path::Path;

impl RootPublicationLease<'_, '_> {
    pub(crate) fn directory(&self) -> &RootedDirectory {
        &self.directory
    }

    pub(crate) fn root(&self) -> &Path {
        self.capability.root()
    }

    pub(crate) fn committed(&self) -> CommitFact {
        self.commit
    }
}
