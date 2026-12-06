use crate::storage::locks::FixedControlError as Error;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::collection::budget::ReservedBytes,
    crate::storage::maintenance::collection::budget::ResourceLimit,
};

use super::super::super::REFERENCE_EPOCH_SIZE;
use super::{ReferenceDomain, ReferenceEpoch};

mod matches;

pub(super) fn reserve_paths(
    domain: &ReferenceDomain,
    expected: &ReferenceEpoch,
    memory: &CleanupMemory,
) -> Result<MemoryReservation, Error> {
    matches::domain(domain, expected)?;
    let paths = [
        Some(&domain.artifact_root),
        Some(&domain.destination_root),
        Some(&domain.writer_path),
        domain.reference_roots[0].as_ref(),
        domain.reference_roots[1].as_ref(),
    ];
    let bytes = paths
        .into_iter()
        .flatten()
        .try_fold(16384usize, |total, path| {
            let length = path.as_os_str().as_encoded_bytes().len().checked_mul(16)?;
            total.checked_add(length)
        })
        .ok_or(Error::Resource(ResourceLimit::ArithmeticOverflow))?;
    memory.reserve(bytes).map_err(Error::Resource)
}

pub(super) fn reserve_images(memory: &CleanupMemory) -> Result<ReservedBytes, Error> {
    let bytes = 2 * REFERENCE_EPOCH_SIZE;
    memory
        .reserve(bytes)
        .map_err(Error::Resource)?
        .bytes(bytes)
        .map_err(Error::Resource)
}
