use super::super::super::locks::COORDINATION_HEADER_BYTES;
use super::super::super::maintenance_budget::MemoryReservation;
use super::super::super::maintenance_controls::{CommitFact, COMMIT_BYTES, SLOT_BYTES};
use super::super::{observation::Observation, record::Record};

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
