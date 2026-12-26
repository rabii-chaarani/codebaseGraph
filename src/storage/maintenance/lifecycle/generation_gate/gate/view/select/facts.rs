use {
    crate::storage::maintenance::lifecycle::controls::decode_commit,
    crate::storage::maintenance::lifecycle::controls::decode_intent,
    crate::storage::maintenance::lifecycle::controls::recovery_step,
    crate::storage::maintenance::lifecycle::controls::RecoveryStep,
    crate::storage::maintenance::lifecycle::controls::SlotFact,
    crate::storage::maintenance::lifecycle::controls::COMMIT_BYTES,
    crate::storage::maintenance::lifecycle::controls::SELECTOR_BYTES,
};

pub(in crate::storage::maintenance::lifecycle::generation_gate) fn observe(
    image: &[u8; SELECTOR_BYTES],
    slots: [Option<SlotFact>; 2],
    nonce: &[u8; 32],
) -> RecoveryStep {
    let commit = decode_commit(&image[..COMMIT_BYTES], nonce).ok();
    let intent = decode_intent(&image[COMMIT_BYTES..], nonce).ok();
    recovery_step(commit, intent, slots)
}
