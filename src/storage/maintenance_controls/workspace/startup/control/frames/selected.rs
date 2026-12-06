use super::SLOT_BYTES;
use crate::storage::maintenance_controls::{
    decode_commit, decode_intent, decode_slot, recovery_step, RecoveryStep, COMMIT_BYTES,
    SELECTOR_BYTES,
};

pub(super) fn active(
    selector: &[u8; SELECTOR_BYTES],
    slots: &[[u8; SLOT_BYTES]; 2],
    nonce: &[u8; 32],
) -> Option<usize> {
    let commit = decode_commit(&selector[..COMMIT_BYTES], nonce).ok();
    let intent = decode_intent(&selector[COMMIT_BYTES..], nonce).ok();
    let slots = [
        decode_slot(&slots[0], nonce).ok(),
        decode_slot(&slots[1], nonce).ok(),
    ];
    match recovery_step(commit, intent, slots) {
        RecoveryStep::Committed(commit) => Some(commit.active),
        _ => None,
    }
}
