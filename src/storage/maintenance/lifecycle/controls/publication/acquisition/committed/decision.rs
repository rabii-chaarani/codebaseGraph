use super::{CommitFact, SELECTOR_BYTES};
use {
    crate::storage::maintenance::lifecycle::controls::decode_commit,
    crate::storage::maintenance::lifecycle::controls::decode_intent,
    crate::storage::maintenance::lifecycle::controls::recovery_step,
    crate::storage::maintenance::lifecycle::controls::RecoveryStep,
    crate::storage::maintenance::lifecycle::controls::SlotFact,
    crate::storage::maintenance::lifecycle::controls::COMMIT_BYTES,
};

pub(super) fn committed(
    bytes: &[u8; SELECTOR_BYTES],
    incarnation: &[u8; 32],
    slots: [Option<SlotFact>; 2],
) -> Option<CommitFact> {
    let commit = decode_commit(&bytes[..COMMIT_BYTES], incarnation).ok();
    let intent = decode_intent(&bytes[COMMIT_BYTES..], incarnation).ok();
    match recovery_step(commit, intent, slots) {
        RecoveryStep::Committed(committed) => Some(committed),
        _ => None,
    }
}
