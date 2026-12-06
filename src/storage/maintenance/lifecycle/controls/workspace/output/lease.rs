use crate::storage::locks::{FixedLockedFile, RootedDirectory};
use crate::storage::maintenance::lifecycle::controls::WorkspaceStartupBinding;
use crate::storage::maintenance::lifecycle::ownership::ReferenceMutation;

mod acquire;
mod parent;
mod revalidate;
mod writers;

/// The live writer lock and reference mutation for one output publication.
pub(in crate::storage::maintenance::lifecycle::controls) struct WorkspaceOutputLease {
    pub(in crate::storage::maintenance::lifecycle::controls) binding: WorkspaceStartupBinding,
    pub(in crate::storage::maintenance::lifecycle::controls) origins: RootedDirectory,
    mutation: ReferenceMutation<'static>,
    writers: FixedLockedFile,
}
