use super::super::super::{
    CleanupMemory, StagingPayloadCertificate, StagingRowWitness, STAGING_ROW_BYTES,
};
use super::StagingIssue;
use crate::storage::maintenance::collection::budget::MemoryReservation;

pub(super) fn reserve(memory: &CleanupMemory) -> Result<MemoryReservation, StagingIssue> {
    Ok(memory.reserve(
        std::mem::size_of::<StagingRowWitness>() * 5
            + std::mem::size_of::<StagingPayloadCertificate>() * 3
            + STAGING_ROW_BYTES * 2
            + 16384,
    )?)
}
