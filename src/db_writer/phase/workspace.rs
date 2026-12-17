use super::*;

use crate::storage::{
    locks, maintenance::lifecycle::ownership::ReferenceMutation, run_workspace::ParentRunScope,
};
pub(super) fn create(parent: &Path, sequence: u64) -> Result<Option<Location>, NativeError> {
    let workspace = parent.join(format!("phase-{}-{sequence}", std::process::id()));
    let parent_scope =
        PHASE_PARENT_RUN.with(|slot| slot.borrow().as_ref().map(|parent| parent.retain()));

    let mutation = mutation(parent_scope.as_ref())?;
    let _startup = startup(parent_scope.as_ref())?;
    let Some(fresh) = crate::storage::layout::create_fresh_reference_root(&workspace)? else {
        return Ok(None);
    };
    let owner = match (parent_scope, mutation) {
        (Some(parent), Some(mutation)) => register::register(&workspace, &fresh, parent, mutation)?,
        _ => None,
    };
    Ok(Some(Location {
        path: workspace.join("request.json"),
        owner,
    }))
}
fn mutation(
    parent: Option<&ParentRunScope>,
) -> Result<Option<ReferenceMutation<'static>>, NativeError> {
    parent
        .map(|p| ReferenceMutation::begin_in_domain(p.domain()))
        .transpose()
}
fn startup(parent: Option<&ParentRunScope>) -> Result<Option<locks::LockedFile>, NativeError> {
    parent
        .map(|p| locks::open_shared_coordination(&p.domain().workspace_startup_path()))
        .transpose()
}
