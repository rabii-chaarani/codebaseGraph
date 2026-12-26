use super::super::super::super::super::{project_binding, projection};
use super::super::{BoundConfiguration, MemoryBox};
use super::{AdmissionError, CleanupMemory, MaintenanceTarget};

#[inline(never)]
pub(super) fn binding(
    memory: &CleanupMemory,
    target: &MaintenanceTarget,
) -> Result<MemoryBox<BoundConfiguration>, AdmissionError> {
    let binding = project_binding(target, memory).map_err(projection)?;
    MemoryBox::new(binding, memory).map_err(AdmissionError::Resource)
}
