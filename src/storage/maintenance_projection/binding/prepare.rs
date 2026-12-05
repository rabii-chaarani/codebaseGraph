use super::{input, output, selectors, BoundConfiguration};
use crate::storage::{
    inventory::MaintenanceTarget, maintenance_budget::CleanupMemory,
    maintenance_projection::ProjectionFailure,
};

pub(crate) fn project_binding(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Result<BoundConfiguration, ProjectionFailure> {
    let mut input = input::prepare(target, memory)?;
    let selected = selectors::read(target, &mut input, memory)?;
    output::resolve(target, input, selected)
}
