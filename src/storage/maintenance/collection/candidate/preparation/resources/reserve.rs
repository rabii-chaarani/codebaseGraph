use super::super::super::control::CONTROL_BYTES;
use super::super::super::{
    admission, CandidateError, CleanupMemory, MaintenanceTarget, MemoryBox, MemoryReservation,
    PreparedCandidate, PreparedTargetBinding,
};

#[inline(never)]
pub(super) fn duplicate_target_binding_boxed(
    binding: &PreparedTargetBinding,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedTargetBinding>, CandidateError> {
    let mut retained = binding.duplicate(memory).map_err(admission)?;
    if !retained.is_current().map_err(admission)? {
        return Err(CandidateError::Stale);
    }
    MemoryBox::new(retained, memory).map_err(|_| CandidateError::ResourceLimit)
}

pub(super) fn reserve_preparation(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Result<MemoryReservation, CandidateError> {
    memory
        .reserve(
            crate::storage::maintenance::inspection::projection::path_charge(
                crate::storage::inventory::target_paths(target)
                    .into_iter()
                    .flatten(),
                24,
                std::mem::size_of::<PreparedCandidate>() + 3 * 4096 + CONTROL_BYTES,
            )
            .map_err(|_| CandidateError::ResourceLimit)?,
        )
        .map_err(|_| CandidateError::ResourceLimit)
}
