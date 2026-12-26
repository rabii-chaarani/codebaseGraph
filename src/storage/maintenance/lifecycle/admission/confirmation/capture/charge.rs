use super::super::super::{FixedControlScratch, MemoryReservation};
use super::{AdmissionError, CleanupMemory, MaintenanceTarget, PreparedLegacyConfirmationSource};

fn legacy_confirmation_charge(target: &MaintenanceTarget) -> Result<usize, AdmissionError> {
    target
        .state_root
        .as_os_str()
        .as_encoded_bytes()
        .len()
        .checked_mul(16)
        .and_then(|x| x.checked_add(16384))
        .and_then(|x| x.checked_add(std::mem::size_of::<PreparedLegacyConfirmationSource>()))
        .ok_or(AdmissionError::Resource(
            crate::storage::maintenance::collection::budget::ResourceLimit::ArithmeticOverflow,
        ))
}

pub(super) fn reserve(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Result<MemoryReservation, AdmissionError> {
    memory
        .reserve(legacy_confirmation_charge(target)?)
        .map_err(AdmissionError::Resource)
}

pub(super) fn scratch(memory: &CleanupMemory) -> Result<FixedControlScratch, AdmissionError> {
    FixedControlScratch::new(
        memory
            .reserve(FixedControlScratch::required_bytes())
            .map_err(AdmissionError::Resource)?,
    )
}
