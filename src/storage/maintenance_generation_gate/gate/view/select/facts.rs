use crate::storage::maintenance_controls::{
    decode_commit, decode_intent, recovery_step, RecoveryStep, SlotFact, COMMIT_BYTES,
    SELECTOR_BYTES,
};

pub(in crate::storage::maintenance_generation_gate) fn observe(
    image: &[u8; SELECTOR_BYTES],
    slots: [Option<SlotFact>; 2],
    nonce: &[u8; 32],
) -> RecoveryStep {
    let commit = decode_commit(&image[..COMMIT_BYTES], nonce).ok();
    let intent = decode_intent(&image[COMMIT_BYTES..], nonce).ok();
    recovery_step(commit, intent, slots)
}
