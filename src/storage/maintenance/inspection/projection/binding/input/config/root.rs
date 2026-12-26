use std::path::PathBuf;
use {
    crate::storage::inventory::real_path, crate::storage::inventory::MaintenanceTarget,
    crate::storage::maintenance::inspection::projection::ProjectionFailure,
};

pub(in crate::storage::maintenance::inspection::projection::binding::input) fn checked_root(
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
