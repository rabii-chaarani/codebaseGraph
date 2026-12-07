use crate::storage::locks::FixedControlError;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};

use super::super::memory::boxed;
use super::{action::Action, pending, GenerationWork};

pub(in crate::storage::maintenance::collection::generation_engine) type PlannedWork =
    Result<MemoryBox<GenerationWork>, FixedControlError>;

pub(in crate::storage::maintenance::collection::generation_engine) fn pending_work(
    action: impl Into<Action>,
    memory: &CleanupMemory,
) -> PlannedWork {
    boxed(
        GenerationWork {
            action: action.into(),
            report: pending(),
        },
        memory,
    )
}
