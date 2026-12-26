use crate::error::NativeError;
use crate::storage::layout::root::FreshReferenceRoot;
use crate::storage::locks::{create_new_coordination_in, RootedDirectory, RunLease};
use crate::storage::maintenance::lifecycle::controls::WorkspaceRegistration;
use {
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    crate::storage::maintenance::lifecycle::ownership::ReferenceMutation,
};

pub(super) fn new_run_lease(fresh: &FreshReferenceRoot) -> Result<RunLease, NativeError> {
    let root = fresh.path();
    let anchor = RootedDirectory::open(root, fresh.identity())?;
    create_new_coordination_in(&anchor, b"lease.lock", &root.join("lease.lock"))
}

pub(super) fn register_fresh_run(
    fresh: &FreshReferenceRoot,
    lease: &RunLease,
    domain: Option<&ReferenceDomain>,
    mutation: Option<&ReferenceMutation<'_>>,
    startup_held: bool,
) -> Option<WorkspaceRegistration> {
    match (domain, mutation, startup_held) {
        (Some(domain), Some(mutation), true) => {
            WorkspaceRegistration::create(fresh, domain, mutation, lease, 1)
                .ok()
                .flatten()
        }
        _ => None,
    }
}
