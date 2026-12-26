use crate::storage::maintenance::lifecycle::admission::{
    AdmissionError, BoundConfiguration, CleanupMemory, FixedControlScratch, MaintenanceTarget,
    MemoryReservation, ReferenceDomain, ReservedBytes,
};

mod path;

pub(super) struct Resources {
    pub(super) floor: MemoryReservation,
    pub(super) scratch: FixedControlScratch,
    pub(super) read: ReservedBytes,
}

pub(super) fn reserve(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    binding: &BoundConfiguration,
    memory: &CleanupMemory,
) -> Result<Resources, AdmissionError> {
    let floor = path::reserve(target, domain, binding, memory)?;
    let scratch = FixedControlScratch::new(
        memory
            .reserve(FixedControlScratch::required_bytes())
            .map_err(AdmissionError::Resource)?,
    )?;
    let read = memory
        .reserve(2048)
        .map_err(AdmissionError::Resource)?
        .bytes(2048)
        .map_err(AdmissionError::Resource)?;
    Ok(Resources {
        floor,
        scratch,
        read,
    })
}
