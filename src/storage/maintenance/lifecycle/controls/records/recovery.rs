use super::super::{CommitFact, IntentFact, RecoveryStep, SlotFact};

mod commitment;
mod intent;
mod witnesses;

/// Decide which exact control image the caller can revalidate and apply.
pub(crate) fn recovery_step(
    commit: Option<CommitFact>,
    pending: Option<IntentFact>,
    slots: [Option<SlotFact>; 2],
) -> RecoveryStep {
    if !witnesses::valid(commit, pending) {
        return RecoveryStep::Unknown;
    }
    if let Some(commit) = commit.filter(|c| commitment::confirmed(*c, pending, &slots)) {
        return RecoveryStep::Committed(commit);
    }
    if let Some(pending) = pending.filter(|i| intent::can_apply(*i, commit, &slots)) {
        if witnesses::matches(&slots, pending.target, pending.after, pending.slot_digest) {
            return RecoveryStep::CommitIntendedSlot(pending);
        }
        return RecoveryStep::RewriteIntendedSlot(pending);
    }
    RecoveryStep::Unknown
}
