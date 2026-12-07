use super::super::super::super::STAGING_ROW_BYTES;
use super::super::CleanupMemory;
use super::{Csv, StagingIssue, StagingRowWitness, LINE_BYTES};
use crate::storage::maintenance::collection::budget::MemoryReservation;

pub(in crate::storage::maintenance::legacy::staging::connector::validate) fn reserve(
    memory: &CleanupMemory,
) -> Result<MemoryReservation, StagingIssue> {
    memory
        .reserve(
            std::mem::size_of::<Csv<'_>>()
                + 4096
                + LINE_BYTES * 2
                + STAGING_ROW_BYTES
                + std::mem::size_of::<StagingRowWitness>() * 2,
        )
        .map_err(Into::into)
}
