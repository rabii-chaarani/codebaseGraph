use super::*;
use crate::storage::{
    locks::{self, FileIdentity, LockedFile},
    maintenance::lifecycle::controls::WorkspaceRegistration,
    run_workspace::ParentRunScope,
};

pub(super) fn create(
    workspace: &Path,
    parent_scope: Option<ParentRunScope>,
) -> Result<Option<Location>, NativeError> {
    let mutation = claim::mutation(parent_scope.as_ref())?;
    let _startup = claim::startup(parent_scope.as_ref())?;
    let Some(fresh) = crate::storage::layout::create_fresh_reference_root(workspace)? else {
        return Ok(None);
    };
    let path = workspace.join("request.json");
    let (Some(parent), Some(mutation)) = (parent_scope, mutation) else {
        return Ok(Some(Location { path, owner: None }));
    };
    let owner = lease(workspace, fresh.identity())?;
    let registration = WorkspaceRegistration::create_with_parent(
        &fresh,
        parent.domain(),
        &mutation,
        &owner,
        3,
        Some(&parent),
    )
    .ok()
    .flatten();
    let owner = claim::retain(registration, owner, mutation, parent);
    Ok(Some(Location { path, owner }))
}
fn lease(workspace: &Path, identity: FileIdentity) -> Result<LockedFile, NativeError> {
    let directory = locks::RootedDirectory::open(workspace, identity)?;
    locks::create_new_coordination_in(&directory, b"lease.lock", &workspace.join("lease.lock"))
}
