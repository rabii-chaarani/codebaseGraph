use crate::storage::maintenance::MaintenanceCursor;

mod codec;
pub(super) mod format;
mod operation;

pub(super) use operation::operation_id;

pub(super) const PROOF_INTENT: u8 = 0;
pub(super) const LEAF_INTENT: u8 = 1;
pub(super) const DETACHED: u8 = 2;
pub(super) const RESET_INTENT: u8 = 3;

/// A checksum is an integrity fact only. Authority comes from fresh role
/// admission plus the original complete producer-bound cohort in the stream.
pub(super) struct Control {
    pub(super) stage: u8,
    pub(super) selected: u8,
    pub(super) source_epoch: u64,
    pub(super) operation: [u8; 32],
    pub(super) proof_digest: [u8; 32],
    pub(super) generation: [u8; 128],
    pub(super) generation_len: u8,
    pub(super) cursor: MaintenanceCursor,
}
