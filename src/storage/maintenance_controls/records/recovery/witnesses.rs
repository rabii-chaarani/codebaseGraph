use super::{CommitFact, IntentFact, SlotFact};

pub(super) fn valid(commit: Option<CommitFact>, intent: Option<IntentFact>) -> bool {
    commit.is_none_or(|commit| commit.active <= 1)
        && intent.is_none_or(|intent| {
            intent.target <= 1 && intent.before.checked_add(1) == Some(intent.after)
        })
}

pub(super) fn matches(
    slots: &[Option<SlotFact>; 2],
    index: usize,
    generation: u64,
    digest: [u8; 32],
) -> bool {
    slots.get(index).is_some_and(|slot| {
        slot.is_some_and(|slot| slot.generation == generation && slot.digest == digest)
    })
}
