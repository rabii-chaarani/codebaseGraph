use crate::storage::maintenance::lifecycle::admission::{
    project_binding, projection, AdmissionError, BoundConfiguration, CleanupMemory,
    MaintenanceTarget,
};

pub(in super::super) fn binding(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Result<BoundConfiguration, AdmissionError> {
    project_binding(target, memory).map_err(projection)
}
