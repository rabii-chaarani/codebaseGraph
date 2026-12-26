mod prepare;
mod publish;

use super::SourceTransition;
use crate::storage::maintenance::{
    collection::budget::MemoryReservation,
    lifecycle::controls::{CommitFact, COMMIT_BYTES, INTENT_BYTES, SLOT_BYTES},
};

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
