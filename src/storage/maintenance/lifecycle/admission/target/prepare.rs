mod digest;
mod paths;
mod scope;

use super::super::{
    project_binding, projection, AdmissionError, CleanupMemory, FixedControlScratch,
    MaintenanceTarget,
};
use super::PreparedTargetBinding;

pub(crate) fn prepare_target_binding(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Result<PreparedTargetBinding, AdmissionError> {
    let binding = project_binding(target, memory).map_err(projection)?;
    let floor = memory
        .reserve(128 * 1024 + std::mem::size_of::<PreparedTargetBinding>())
        .map_err(AdmissionError::Resource)?;
    let root_path = paths::artifact_root(&binding);
    let mut scratch = FixedControlScratch::new(
        memory
            .reserve(FixedControlScratch::required_bytes())
            .map_err(AdmissionError::Resource)?,
    )?;
    let scope = scope::TargetScope::capture(root_path, &mut scratch)?;
    let parents = paths::TargetParents::prepare(target, &mut scratch)?;
    let digest = digest::binding(&binding, &scope, &parents);
    parents.finish(scope, binding, scratch, floor, digest)
}
