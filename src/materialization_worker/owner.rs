use super::*;
pub(super) struct WorkerWorkspaceOwner {
    registration: WorkspaceRegistration,
    owner: crate::storage::locks::LockedFile,
    mutation: ReferenceMutation<'static>,
}
impl WorkerWorkspaceOwner {
    fn finish_if_empty(self) {
        let _ = self.registration.terminal(
            &self.owner,
            &self.mutation,
            WorkspaceDisposition::PublishedConsumed,
        );
    }
}

/// Call only before child preparation or after authenticated containment-empty
/// proof. Unknown teardown paths deliberately retain their Building control.
pub(super) fn finish_empty_worker_workspace(owner: Option<WorkerWorkspaceOwner>, workspace: &Path) {
    if let Some(owner) = owner {
        owner.finish_if_empty();
    }
    cleanup_worker_workspace(workspace);
}

pub(super) fn register(
    workspace: &Path,
    fresh: &crate::storage::layout::root::FreshReferenceRoot,
    domain: &ReferenceDomain,
    mutation: ReferenceMutation<'static>,
) -> Result<Option<WorkerWorkspaceOwner>, String> {
    let anchor = crate::storage::locks::RootedDirectory::open(workspace, fresh.identity())
        .map_err(|error| error.to_string())?;
    let owner = crate::storage::locks::create_new_coordination_in(
        &anchor,
        b"lease.lock",
        &workspace.join("lease.lock"),
    )
    .map_err(|error| error.to_string())?;
    Ok(
        WorkspaceRegistration::create(fresh, domain, &mutation, &owner, 2)
            .ok()
            .flatten()
            .map(|registration| WorkerWorkspaceOwner {
                registration,
                owner,
                mutation,
            }),
    )
}
