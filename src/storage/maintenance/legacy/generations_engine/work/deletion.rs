use super::{
    boxed, work, Action, CleanupMemory, FixedControlError, Job, LegacyNativeWork, MemoryBox,
};
use crate::storage::maintenance::legacy::generations_engine::{LeafAction, RootAction};

impl LegacyNativeWork {
    pub(in crate::storage::maintenance::legacy::generations_engine) fn prepare_root(
        job: MemoryBox<Job>,
        action: RootAction,
        memory: &CleanupMemory,
    ) -> Result<Option<MemoryBox<Self>>, FixedControlError> {
        work(job, Action::Root(boxed(action, memory)?), memory)
    }

    pub(in crate::storage::maintenance::legacy::generations_engine) fn prepare_leaf(
        job: MemoryBox<Job>,
        action: LeafAction,
        memory: &CleanupMemory,
    ) -> Result<Option<MemoryBox<Self>>, FixedControlError> {
        work(job, Action::Leaf(boxed(action, memory)?), memory)
    }
}
