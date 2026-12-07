use super::super::super::super::{StagingPayloadCertificate, STAGING_ROW_BYTES};
use super::super::super::Scanner;
use super::{CleanupMemory, MemoryReservation, Span, StagingIssue, StagingRowWitness};

pub(super) fn reserve(memory: &CleanupMemory) -> Result<MemoryReservation, StagingIssue> {
    memory
        .reserve(
            std::mem::size_of::<StagingRowWitness>() * 5
                + std::mem::size_of::<StagingPayloadCertificate>() * 3
                + std::mem::size_of::<Scanner<'_>>()
                + std::mem::size_of::<[Option<Span>; 127]>()
                + STAGING_ROW_BYTES * 2
                + 16384,
        )
        .map_err(Into::into)
}
