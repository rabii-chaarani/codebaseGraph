use crate::storage::{
    inventory::{real_path, MaintenanceTarget},
    maintenance_projection::ProjectionFailure,
};
use std::path::PathBuf;

pub(in crate::storage::maintenance_projection::binding::input) fn checked_root(
    target: &MaintenanceTarget,
) -> Result<PathBuf, ProjectionFailure> {
    if !target.repository_root.is_absolute() || !real_path(&target.repository_root) {
        return Err(ProjectionFailure::InvalidObject);
    }
    let conventional = target.repository_root.join(".codebaseGraph");
    if target.state_root != conventional || !real_path(&conventional) {
        return Err(ProjectionFailure::InvalidObject);
    }
    Ok(conventional)
}
