use crate::storage::maintenance::legacy::stream::protocol::frame::fingerprint::FrameFingerprint;

pub(super) fn valid(appending: bool, frame: FrameFingerprint, checkpoint_len: u64) -> bool {
    let checkpoint_valid =
        checkpoint_len <= 2048 || (frame.kind.is_native_cohort() && checkpoint_len == 3968);
    let pending_valid = appending || (frame.len == 0 && frame.digest == [0; 32]);
    checkpoint_valid && pending_valid
}
