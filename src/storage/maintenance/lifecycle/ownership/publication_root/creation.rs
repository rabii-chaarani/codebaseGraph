use crate::error::NativeError;
use crate::storage::locks::{FileIdentity, LockMode, LockedFile, RootedDirectory};

/// Creation-only evidence. This type has no public constructor and is minted
/// only by the genuine fresh-root branch while retaining actual Exclusive use.
pub(crate) struct FreshPublicationRoot<'a> {
    pub(in crate::storage::maintenance::lifecycle::ownership) anchor: &'a RootedDirectory,
    pub(in crate::storage::maintenance::lifecycle::ownership) root_use: &'a LockedFile,
    pub(in crate::storage::maintenance::lifecycle::ownership) incarnation: [u8; 32],
}
impl FreshPublicationRoot<'_> {
    pub(crate) fn anchor(&self) -> &RootedDirectory {
        self.anchor
    }
    pub(crate) fn incarnation(&self) -> [u8; 32] {
        self.incarnation
    }
    pub(crate) fn coordination_identity(&self) -> std::io::Result<FileIdentity> {
        // Only the exclusive holder can publish controls for this
        // incarnation. The anchor alone carries no publication permission.
        if self.root_use.mode() != LockMode::Exclusive {
            return Err(std::io::ErrorKind::InvalidInput.into());
        }
        self.root_use.identity().map_err(|error| match error {
            NativeError::Io(error) => error,
            _ => std::io::ErrorKind::InvalidInput.into(),
        })
    }
}
