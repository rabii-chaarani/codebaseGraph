use crate::storage::maintenance::legacy::association::{
    CleanupMemory, LegacyAssociationPreparation, LegacyIssue, MemoryReservation, Path,
    ResourceLimit,
};

pub(super) fn reserve(
    repository: &Path,
    artifacts: &Path,
    memory: &CleanupMemory,
) -> Result<MemoryReservation, LegacyIssue> {
    let charge = std::mem::size_of::<LegacyAssociationPreparation>()
        .checked_add(repository.as_os_str().as_encoded_bytes().len())
        .and_then(|n| n.checked_add(artifacts.as_os_str().as_encoded_bytes().len()))
        .and_then(|n| n.checked_add(32768))
        .ok_or(ResourceLimit::ArithmeticOverflow)?;
    Ok(memory.reserve(charge)?)
}
