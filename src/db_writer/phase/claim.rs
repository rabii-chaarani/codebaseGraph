use super::*;

use crate::storage::{
    locks, maintenance::lifecycle::ownership::ReferenceMutation, run_workspace::ParentRunScope,
};
pub(super) fn mutation(
    parent: Option<&ParentRunScope>,
) -> Result<Option<ReferenceMutation<'static>>, NativeError> {
    parent
        .map(|p| ReferenceMutation::begin_in_domain(p.domain()))
        .transpose()
}
pub(super) fn startup(
    parent: Option<&ParentRunScope>,
) -> Result<Option<locks::LockedFile>, NativeError> {
    parent
        .map(|p| locks::open_shared_coordination(&p.domain().workspace_startup_path()))
        .transpose()
}

pub(super) fn retain(
    registration: Option<crate::storage::maintenance::lifecycle::controls::WorkspaceRegistration>,
    owner: locks::LockedFile,
    mutation: ReferenceMutation<'static>,
    parent: ParentRunScope,
) -> Option<PhaseWorkspaceOwner> {
    registration.map(|registration| PhaseWorkspaceOwner {
        registration,
        owner,
        mutation,
        _parent: parent,
    })
}
