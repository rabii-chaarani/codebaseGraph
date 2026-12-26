use super::super::{invalid, AdmissionError, CleanupMemory, MaintenanceTarget, Problem};
use super::prepare_target_binding;

pub(crate) fn observe_maintenance_binding(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Result<[u8; 32], AdmissionError> {
    let mut binding = prepare_target_binding(target, memory)?;
    if binding.is_legacy() {
        return Err(invalid(Problem::InvalidRecord));
    }
    binding.is_current()?;
    Ok(binding.digest())
}
