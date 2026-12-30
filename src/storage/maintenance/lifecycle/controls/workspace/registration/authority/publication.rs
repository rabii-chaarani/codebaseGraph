use super::{validate, WorkspaceOwnerCapability};
use crate::error::NativeError;
use crate::storage::locks::FileIdentity;
use crate::storage::maintenance::lifecycle::ownership::PublicationRootAuthority;
use std::path::Path;

impl PublicationRootAuthority for WorkspaceOwnerCapability<'_, '_> {
    fn root(&self) -> &Path {
        &self.registration.startup.root
    }
    fn root_identity(&self) -> FileIdentity {
        self.registration.startup.scope.root
    }
    fn coordination_identity(&self) -> FileIdentity {
        self.registration.startup.scope.owner
    }
    fn incarnation(&self) -> [u8; 32] {
        self.registration.startup.scope.nonce
    }
    #[cfg(test)]
    fn cohort_identity(&self) -> FileIdentity {
        self.registration.startup.scope_file
    }
    fn revalidate(&self) -> Result<bool, NativeError> {
        validate::current(self)
    }
}
