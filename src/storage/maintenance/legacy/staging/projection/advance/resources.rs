use super::super::super::{scan::Scanner, Span};
use super::{CleanupMemory, StagingIssue, StagingProjectionBatch};
use crate::storage::maintenance::collection::budget::MemoryReservation;

pub(super) fn reserve(memory: &CleanupMemory) -> Result<MemoryReservation, StagingIssue> {
    memory
        .reserve(
            std::mem::size_of::<StagingProjectionBatch>() * 4
                + std::mem::size_of::<Scanner<'_>>()
                + std::mem::size_of::<[Option<Span>; 127]>()
                + 32768,
        )
        .map_err(Into::into)
}
