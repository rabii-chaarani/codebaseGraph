use crate::storage::inventory::MaintenanceTarget;
use crate::storage::layout::managed::paths::artifacts_root;
use crate::storage::maintenance_admission::{
    prepare_target_binding, PreparedTargetBinding, RootOriginBinding,
};
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_generations::discovery::scan::failure::WalkError;
use crate::storage::maintenance_generations::scope::current_origin_scope;
use std::path::Path;

pub(super) fn capture(
    target: &MaintenanceTarget,
    path: &Path,
    memory: &CleanupMemory,
) -> Result<(RootOriginBinding, PreparedTargetBinding), WalkError> {
    let origin_scope = current_origin_scope(&artifacts_root(path), memory)
        .map_err(WalkError::Observation)?
        .ok_or(WalkError::Untracked)?;
    let binding = prepare_target_binding(target, memory).map_err(WalkError::Admission)?;
    Ok((origin_scope, binding))
}
