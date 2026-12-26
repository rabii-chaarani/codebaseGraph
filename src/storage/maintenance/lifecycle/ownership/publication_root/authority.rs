use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::FileIdentity;

use super::super::ArtifactUseLease;

/// Borrows actual Exclusive root ownership throughout genuine domain creation.
/// Fixed identities are captured before invoking other creation factories; no
/// factory needs to reopen the exclusively locked coordination header.
pub(crate) struct RootCreationAuthority<'a> {
    pub(in crate::storage::maintenance::lifecycle::ownership) lease: &'a ArtifactUseLease,
    pub(in crate::storage::maintenance::lifecycle::ownership) nonce: [u8; 32],
    pub(in crate::storage::maintenance::lifecycle::ownership) cohort: FileIdentity,
    pub(in crate::storage::maintenance::lifecycle::ownership) binding: FileIdentity,
}
impl RootCreationAuthority<'_> {
    pub(crate) fn root(&self) -> &Path {
        // Expose the root observed under the live exclusive use lock.
        &self.lease.root
    }
    pub(crate) fn root_identity(&self) -> FileIdentity {
        self.lease.identity
    }
    pub(crate) fn coordination_identity(&self) -> Result<FileIdentity, NativeError> {
        self.lease.lock.identity()
    }
    pub(crate) fn incarnation(&self) -> Result<[u8; 32], NativeError> {
        // This nonce was captured before any subsidiary controls were written.
        Ok(self.nonce)
    }
    pub(crate) fn cohort_identity(&self) -> Result<FileIdentity, NativeError> {
        Ok(self.cohort)
    }
    pub(crate) fn publication_binding_identity(&self) -> Result<FileIdentity, NativeError> {
        // The binding is pinned to the record created with this root.
        Ok(self.binding)
    }
}
