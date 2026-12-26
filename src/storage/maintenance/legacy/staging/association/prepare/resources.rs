use super::super::witness::keys::StagingKey;
use super::{CleanupMemory, ReplayStagingCertificates, StagingIssue, StagingWitnesses};
use crate::storage::maintenance::collection::budget::MemoryReservation;

pub(super) fn reserve<R: ReplayStagingCertificates + ?Sized>(
    memory: &CleanupMemory,
) -> Result<MemoryReservation, StagingIssue> {
    memory
        .reserve(
            std::mem::size_of::<StagingWitnesses<'_, R>>() * 3
                + std::mem::size_of::<StagingKey>() * 20
                + 32768,
        )
        .map_err(Into::into)
}
