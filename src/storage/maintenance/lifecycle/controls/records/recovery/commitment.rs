use super::{witnesses, CommitFact, IntentFact, SlotFact};

pub(super) fn confirmed(
    commit: CommitFact,
    intent: Option<IntentFact>,
    slots: &[Option<SlotFact>; 2],
) -> bool {
    intent.is_none_or(|intent| {
        commit.generation == intent.after
            && commit.active == intent.target
            && commit.slot_digest == intent.slot_digest
    }) && witnesses::matches(slots, commit.active, commit.generation, commit.slot_digest)
}
