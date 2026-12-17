use super::*;

use crate::storage::{
    layout::root::FreshReferenceRoot,
    maintenance::lifecycle::{controls::WorkspaceRegistration, ownership::ReferenceMutation},
    run_workspace::ParentRunScope,
};
pub(super) fn register(
    workspace: &Path,
    fresh: &FreshReferenceRoot,
    parent: ParentRunScope,
    mutation: ReferenceMutation<'static>,
) -> Result<Option<PhaseWorkspaceOwner>, NativeError> {
    let directory = crate::storage::locks::RootedDirectory::open(workspace, fresh.identity())?;
    let owner = crate::storage::locks::create_new_coordination_in(
        &directory,
        b"lease.lock",
        &workspace.join("lease.lock"),
    )?;

    let registration = WorkspaceRegistration::create_with_parent(
        fresh,
        parent.domain(),
        &mutation,
        &owner,
        3,
        Some(&parent),
    )
    .ok()
    .flatten();
    Ok(registration.map(|registration| PhaseWorkspaceOwner {
        registration,
        owner,
        mutation,
        _parent: parent,
    }))
}
