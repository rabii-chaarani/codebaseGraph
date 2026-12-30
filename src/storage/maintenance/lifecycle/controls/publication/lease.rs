use super::super::{CommitFact, PublisherBinding};
use crate::storage::locks::{FileIdentity, FixedLockedFile, RootedDirectory};
use crate::storage::maintenance::lifecycle::ownership::PublicationRootAuthority;

#[cfg(test)]
mod inspect;

/// An existing publication admitted while holding the producer capability
/// and the selector's exclusive lock.
pub(crate) struct RootPublicationLease<'a, 'root> {
    pub(super) selector: FixedLockedFile,
    pub(super) directory: RootedDirectory,
    pub(super) capability: &'a mut (dyn PublicationRootAuthority + 'root),
    pub(super) binding: PublisherBinding,
    pub(super) binding_identity: FileIdentity,
    pub(super) commit: CommitFact,
    pub(super) usable: bool,
}

#[cfg(test)]
impl RootPublicationLease<'_, '_> {
    pub(crate) fn binding(&self) -> &PublisherBinding {
        // These identities and the incarnation were validated with the
        // selector lock held.
        &self.binding
    }

    /// Identify the durable binding file checked at admission.
    pub(crate) fn publication_binding_identity(&self) -> FileIdentity {
        self.binding_identity
    }

    /// Identify the cohort held by the borrowed producer capability.
    pub(crate) fn root_cohort_identity(&self) -> FileIdentity {
        self.capability.cohort_identity()
    }
}
