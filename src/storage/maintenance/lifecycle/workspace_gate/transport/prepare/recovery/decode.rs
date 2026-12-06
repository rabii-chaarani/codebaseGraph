use {
    crate::storage::maintenance::lifecycle::controls::decode_commit,
    crate::storage::maintenance::lifecycle::controls::decode_intent,
    crate::storage::maintenance::lifecycle::controls::decode_slot,
    crate::storage::maintenance::lifecycle::controls::recovery_step,
    crate::storage::maintenance::lifecycle::controls::RecoveryStep,
    crate::storage::maintenance::lifecycle::controls::COMMIT_BYTES,
    crate::storage::maintenance::lifecycle::controls::SLOT_BYTES,
};

use super::Frames;

pub(super) fn inspect(frames: &Frames, nonce: &[u8; 32]) -> RecoveryStep {
    let commit = decode_commit(&frames.selector[..COMMIT_BYTES], nonce).ok();
    let intent = decode_intent(&frames.selector[COMMIT_BYTES..], nonce).ok();
    let slots = [
        decode_slot(&frames.data[0], nonce).ok(),
        decode_slot(&frames.data[1], nonce).ok(),
    ];
    recovery_step(commit, intent, slots)
}

pub(super) fn intended_slot(frames: &Frames) -> &[u8; SLOT_BYTES] {
    let start = COMMIT_BYTES + 96;
    frames.selector[start..start + SLOT_BYTES]
        .try_into()
        .unwrap()
}
