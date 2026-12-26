use crate::storage::maintenance::lifecycle::controls::{
    decode_commit, decode_intent, decode_slot, number, recovery_step, RecoveryStep, COMMIT_BYTES,
    SELECTOR_BYTES, SLOT_BYTES,
};

pub(in crate::storage::maintenance::lifecycle::controls) fn committed_payload<'a>(
    selector: &[u8; SELECTOR_BYTES],
    images: &'a [[u8; SLOT_BYTES]; 2],
    nonce: &[u8; 32],
) -> Option<&'a [u8]> {
    let commit = decode_commit(&selector[..COMMIT_BYTES], nonce).ok();
    let intent = decode_intent(&selector[COMMIT_BYTES..], nonce).ok();
    let slots = [
        decode_slot(&images[0], nonce).ok(),
        decode_slot(&images[1], nonce).ok(),
    ];
    match recovery_step(commit, intent, slots) {
        RecoveryStep::Committed(commit) => {
            let slot = &images[commit.active];
            let len = number(&slot[48..56]) as usize;
            Some(&slot[56..56 + len])
        }
        _ => None,
    }
}
