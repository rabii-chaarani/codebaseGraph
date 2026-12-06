use crate::storage::locks::{FixedLockedFile, RootedDirectory};
use crate::storage::maintenance_controls::WorkspaceStartupBinding;
use crate::storage::maintenance_ownership::ReferenceMutation;

mod acquire;
mod parent;
mod revalidate;
mod writers;

/// The live writer lock and reference mutation for one output publication.
pub(in crate::storage::maintenance_controls) struct WorkspaceOutputLease {
    pub(in crate::storage::maintenance_controls) binding: WorkspaceStartupBinding,
    pub(in crate::storage::maintenance_controls) origins: RootedDirectory,
    mutation: ReferenceMutation<'static>,
    writers: FixedLockedFile,
}
