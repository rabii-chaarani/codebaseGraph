use crate::storage::maintenance::lifecycle::admission::{
    AdmissionError, BoundConfiguration, CleanupMemory, MaintenanceTarget, MemoryReservation,
    PreparedCanonical, ReferenceDomain,
};

use crate::storage::maintenance::inspection::projection::path_charge;

pub(super) fn reserve(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    binding: &BoundConfiguration,
    memory: &CleanupMemory,
) -> Result<MemoryReservation, AdmissionError> {
    memory
        .reserve(
            path_charge(
                [
                    Some(target.repository_root.as_path()),
                    Some(target.state_root.as_path()),
                    Some(binding.storage.as_path()),
                    Some(binding.config_path.as_path()),
                    Some(domain.artifact_root()),
                    binding.direct.as_ref().map(|p| p.database.as_path()),
                    binding.direct.as_ref().map(|p| p.manifest.as_path()),
                ]
                .into_iter()
                .flatten(),
                32,
                std::mem::size_of::<PreparedCanonical>(),
            )
            .map_err(AdmissionError::Resource)?,
        )
        .map_err(AdmissionError::Resource)
}
