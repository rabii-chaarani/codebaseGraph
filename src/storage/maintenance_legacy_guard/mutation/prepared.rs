mod prepare;
mod publish;

use super::super::super::maintenance_budget::MemoryReservation;
use super::super::super::maintenance_controls::{
    CommitFact, COMMIT_BYTES, INTENT_BYTES, SLOT_BYTES,
};
use super::SourceTransition;

/// Encoded source state prepared outside the execution permit. The owner
/// separately verifies physical custody before using the images.
pub(in crate::storage) struct PreparedSourcePublication {
    update: SourceTransition,
    slot: [u8; SLOT_BYTES],
    intent: [u8; INTENT_BYTES],
    commit_image: [u8; COMMIT_BYTES],
    commit: CommitFact,
    _floor: MemoryReservation,
}
