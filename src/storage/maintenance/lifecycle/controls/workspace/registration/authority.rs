use super::WorkspaceRegistration;
use crate::storage::locks::LockedFile;
use crate::storage::maintenance::lifecycle::ownership::ReferenceMutation;

mod publication;
mod validate;

/// Live publisher proof for one registered workspace. The mutation retains
/// the parent producer, and the borrowed owner and startup locks keep the
/// workspace incarnation stable for the entire control read and write.
pub(super) struct WorkspaceOwnerCapability<'a, 'mutation> {
    pub(super) registration: &'a WorkspaceRegistration,
    pub(super) owner: &'a LockedFile,
    pub(super) mutation: &'a ReferenceMutation<'mutation>,
    pub(super) gate: &'a LockedFile,
}
