use crate::storage::maintenance_legacy_stream::protocol::header::intent::StreamIntent;

pub(super) fn valid(intent: StreamIntent, checkpoint_len: u64) -> bool {
    let checkpoint_valid =
        checkpoint_len <= 2048 || (intent.kind.is_native_cohort() && checkpoint_len == 3968);
    let pending_valid = intent.pending() || (intent.len == 0 && intent.digest == [0; 32]);
    checkpoint_valid && pending_valid
}
