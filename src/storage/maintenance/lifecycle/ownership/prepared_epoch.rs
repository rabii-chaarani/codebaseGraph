use crate::storage::locks::{FixedFileStamp, COORDINATION_HEADER_BYTES};
use {
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::collection::budget::ReservedBytes,
};

use super::{ReferenceDomain, ReferenceEpoch};

pub(super) mod advisory;
mod local;
mod prepare;

use prepare::control_paths::ControlPaths;

/// Owns the prechecked epoch images and their reservation. Mutation borrows
/// a frame backed by these images while holding independently acquired guards.
pub(in crate::storage) struct PreparedEpoch {
    domain: ReferenceDomain,
    expected: ReferenceEpoch,
    controls: ControlPaths,
    images: ReservedBytes,
    cohort: FixedFileStamp,
    header: [u8; COORDINATION_HEADER_BYTES],
    _paths: MemoryReservation,
}
