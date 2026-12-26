use super::{FixedControlError, Job, LegacyNativeWork, MemoryBox};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::guard::LegacyPhase;
use {
    crate::storage::maintenance::legacy::generations_engine::prepare_transition,
    crate::storage::maintenance::legacy::generations_engine::work,
    crate::storage::maintenance::legacy::generations_engine::Action,
};

pub(super) fn prepare(
    mut job: MemoryBox<Job>,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<LegacyNativeWork>>, FixedControlError> {
    prepare_transition(&mut job, LegacyPhase::Retiring, memory)?;
    work(job, Action::Retire, memory)
}
