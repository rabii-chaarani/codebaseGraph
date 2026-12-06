use super::super::{observation::Observation, record::Record};
use crate::storage::locks::COORDINATION_HEADER_BYTES;
use crate::storage::maintenance::collection::budget::MemoryReservation;
use {
    crate::storage::maintenance::lifecycle::controls::CommitFact,
    crate::storage::maintenance::lifecycle::controls::COMMIT_BYTES,
    crate::storage::maintenance::lifecycle::controls::SLOT_BYTES,
};

/// Advisory decoding of an exact owned intent. The later exclusive source
/// callback verifies current custody before publishing these prepared images.
pub(in crate::storage) struct PreparedSourceRecovery {
    pub(in crate::storage) before: Observation,
    pub(in crate::storage) after: Record,
    pub(in crate::storage) commit: CommitFact,
    pub(super) slot: [u8; SLOT_BYTES],
    pub(super) commit_image: [u8; COMMIT_BYTES],
    pub(super) gate_header: [u8; COORDINATION_HEADER_BYTES],
    pub(super) owner_header: [u8; COORDINATION_HEADER_BYTES],
    pub(super) _floor: MemoryReservation,
}
