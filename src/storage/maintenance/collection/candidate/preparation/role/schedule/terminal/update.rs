use super::super::super::super::super::MemoryBox;
use super::super::super::super::super::{admission, CleanupMemory};
use super::{CandidateError, Work};

#[inline(never)]
pub(super) fn scheduled_terminal_work(
    metadata: MemoryBox<crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata>,
    scope: &crate::storage::maintenance::lifecycle::admission::RootOriginBinding,
    cursor: &crate::storage::maintenance::MaintenanceCursor,
    work: Work,
    memory: &CleanupMemory,
) -> Result<Work, CandidateError> {
    let update = crate::storage::maintenance::lifecycle::admission::prepare_metadata_control(
        scope,
        metadata
            .committed()
            .ok_or(CandidateError::InvalidEvidence)?,
        &cursor.encode(),
        memory,
    )
    .map_err(admission)?;
    Ok(Work::Scheduled {
        metadata,
        update: MemoryBox::new(update, memory).map_err(|_| CandidateError::ResourceLimit)?,
        inner: MemoryBox::new(work, memory).map_err(|_| CandidateError::ResourceLimit)?,
    })
}
