use super::*;
#[derive(PartialEq, Eq)]
pub(super) enum WorkspaceFinish {
    Complete,
    Retained,
    Busy,
}

pub(super) struct WorkerWorkspaceOwner {
    registration: WorkspaceRegistration,
    owner: crate::storage::locks::LockedFile,
    mutation: ReferenceMutation<'static>,
}
impl WorkerWorkspaceOwner {
    pub(super) fn collect_published(self) -> WorkspaceFinish {
        self.finish_if_empty(true)
    }
    fn finish_if_empty(self, collect: bool) -> WorkspaceFinish {
        let terminal = self.registration.seal_empty_worker(
            &self.owner,
            &self.mutation,
            WorkspaceDisposition::PublishedConsumed,
        );
        drop(self.owner);
        drop(self.mutation);
        match terminal {
            Ok(false) => WorkspaceFinish::Busy,
            Err(_) => WorkspaceFinish::Retained,
            Ok(true) if collect && !self.registration.collect_finished_worker() => {
                WorkspaceFinish::Retained
            }
            Ok(true) => WorkspaceFinish::Complete,
        }
    }
}

/// Call only before child preparation or after authenticated containment-empty
/// proof. Unknown teardown paths deliberately retain their Building control.
pub(super) fn finish_empty_worker_workspace(
    owner: Option<WorkerWorkspaceOwner>,
    workspace: &Path,
) -> WorkspaceFinish {
    if let Some(owner) = owner {
        owner.finish_if_empty(false)
    } else {
        cleanup_worker_workspace(workspace);
        WorkspaceFinish::Complete
    }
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
