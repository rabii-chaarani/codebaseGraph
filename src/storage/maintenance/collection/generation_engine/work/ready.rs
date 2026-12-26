use crate::storage::{
    locks::FixedControlError,
    maintenance::collection::budget::{CleanupMemory, MemoryBox},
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
