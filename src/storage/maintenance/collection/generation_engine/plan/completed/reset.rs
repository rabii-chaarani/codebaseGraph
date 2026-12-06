use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::lifecycle::generations::GENERATION_PROOF_BYTES;

use super::super::super::control::{operation_id, Control, RESET_INTENT};
use super::record::Record;

pub(super) fn control(
    record: Record,
    generation: [u8; 128],
    generation_len: u8,
    proof: &[u8; GENERATION_PROOF_BYTES],
) -> Result<Control, FixedControlError> {
    // Match both the durable completion record and the closed outside-root gate
    // before publishing the intent to reset this generation's own stream.
    Ok(Control {
        stage: RESET_INTENT,
        selected: 12,
        source_epoch: u64::from_le_bytes(proof[8..16].try_into().unwrap()),
        operation: operation_id()?,
        proof_digest: record.proof_digest,
        generation,
        generation_len,
        cursor: record.cursor,
    })
}
