use super::RootedDirectory;
use crate::storage::locks::FileIdentity;
use std::fs::File;

impl RootedDirectory {
    pub(in crate::storage::locks::rooted) fn bound(
        directory: File,
        identity: FileIdentity,
    ) -> Self {
        Self {
            directory,
            identity,
            _same_thread: std::marker::PhantomData,
        }
    }
    /// Nonlocking pin of the same actual directory incarnation. Native-use
    /// leases retain this handle without exporting namespace mutation authority.
    pub(crate) fn pin_handle(&self) -> std::io::Result<File> {
        self.directory.try_clone()
    }
    pub(crate) fn identity(&self) -> FileIdentity {
        self.identity
    }
    pub(crate) fn metadata(&self) -> std::io::Result<std::fs::Metadata> {
        self.directory.metadata()
    }
}
