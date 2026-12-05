mod direct;
mod storage;

use super::{input::BindingInput, selectors::Selectors, BoundConfiguration};
use crate::storage::{
    inventory::{bound_roles_overlap_paths, MaintenanceTarget},
    locks::path_identity,
    maintenance_projection::ProjectionFailure,
};

pub(super) fn resolve(
    target: &MaintenanceTarget,
    input: BindingInput,
    selected: Selectors,
) -> Result<BoundConfiguration, ProjectionFailure> {
    let storage = storage::select(target, &selected.storage, &input.conventional)?;
    let direct = direct::select(target, &selected, &input.conventional)?;
    if bound_roles_overlap_paths(target, storage, direct.as_ref()) {
        return Err(ProjectionFailure::InvalidObject);
    }
    Ok(BoundConfiguration {
        storage: storage.clone(),
        direct,
        config_path: input.config_path,
        config_stamp: selected.stamp,
        repository: path_identity(&target.repository_root)
            .map_err(|_| ProjectionFailure::Changed)?,
        state: path_identity(&target.state_root).map_err(|_| ProjectionFailure::Changed)?,
        _paths: input.paths,
        _projected_paths: selected.charge,
    })
}
