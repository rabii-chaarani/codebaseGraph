use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::{CursorAddress, MaintenanceCursor, WorkCategory};
use crate::storage::maintenance_generation_gate::wire::fingerprint::digest;
use crate::storage::maintenance_generations::PreparedGeneration;

use super::super::super::super::control::{operation_id, Control, PROOF_INTENT};

pub(super) fn control(
    mut cursor: MaintenanceCursor,
    prepared: &PreparedGeneration,
    address: CursorAddress,
    len: usize,
    source_epoch: u64,
) -> Result<Control, FixedControlError> {
    let proof = prepared.inventory().encode_proof();
    cursor.inspected(WorkCategory::Generation, address);
    Ok(Control {
        stage: PROOF_INTENT,
        selected: 0,
        source_epoch,
        operation: operation_id()?,
        proof_digest: digest(&proof),
        generation: address.0,
        generation_len: len as u8,
        cursor,
    })
}
