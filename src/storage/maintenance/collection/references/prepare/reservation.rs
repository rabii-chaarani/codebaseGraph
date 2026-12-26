use super::{CleanupMemory, MaintenanceTarget, ReferenceDomain, ReferenceIssue};
use {
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::collection::budget::ResourceLimit,
};

pub(super) fn reserve(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    memory: &CleanupMemory,
) -> Result<MemoryReservation, ReferenceIssue> {
    let mut charge = 32768usize;
    for path in [
        Some(target.repository_root.as_path()),
        Some(target.state_root.as_path()),
        target.storage_root.as_deref(),
        target.direct_pair.as_ref().map(|p| p.database.as_path()),
        target.direct_pair.as_ref().map(|p| p.manifest.as_path()),
        Some(domain.artifact_root()),
    ]
    .into_iter()
    .flatten()
    {
        charge = charge
            .checked_add(
                path.as_os_str()
                    .as_encoded_bytes()
                    .len()
                    .checked_mul(32)
                    .ok_or(ResourceLimit::ArithmeticOverflow)?,
            )
            .ok_or(ResourceLimit::ArithmeticOverflow)?;
    }
    memory.reserve(charge).map_err(Into::into)
}
