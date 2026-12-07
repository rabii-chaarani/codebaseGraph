use super::{witnesses, CommitFact, IntentFact, SlotFact};

pub(super) fn can_apply(
    intent: IntentFact,
    commit: Option<CommitFact>,
    slots: &[Option<SlotFact>; 2],
) -> bool {
    commit.is_none_or(|commit| {
        commit.generation == intent.before
            && commit.active == 1 - intent.target
            && witnesses::matches(slots, commit.active, commit.generation, commit.slot_digest)
    })
}
